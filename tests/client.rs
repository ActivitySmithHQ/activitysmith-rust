//! Sends every request over HTTP to a local server.

use std::sync::{Arc, Mutex};

use activitysmith::transport::{Request, Response, Transport, TransportFuture};
use activitysmith::*;
use serde_json::{Value as Json, json};
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TIME: &str = "2026-12-02T08:00:00.000Z";

async fn server(response: ResponseTemplate) -> (MockServer, ActivitySmith) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(response)
        .mount(&server)
        .await;
    let activitysmith = ActivitySmith::builder(" test_key\n")
        .base_url(server.uri())
        .build()
        .unwrap();

    (server, activitysmith)
}

fn ok(body: Json) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

/// The method, path with query, and JSON body of the only request.
async fn only_request(server: &MockServer) -> (String, String, Json) {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    let header = |name: &str| request.headers.get(name).map(|v| v.to_str().unwrap());
    assert_eq!(header("authorization"), Some("Bearer test_key"));
    assert_eq!(header("accept"), Some("application/json"));
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        header("x-activitysmith-sdk"),
        Some(&*format!("rust-v{version}"))
    );
    assert_eq!(
        header("user-agent"),
        Some(&*format!("activitysmith-rust/{version}"))
    );
    assert_eq!(
        header("content-type"),
        (!request.body.is_empty()).then_some("application/json")
    );
    let body = if request.body.is_empty() {
        Json::Null
    } else {
        serde_json::from_slice(&request.body).unwrap()
    };
    let query = request.url.query().map(|query| format!("?{query}"));

    (
        request.method.to_string(),
        format!("{}{}", request.url.path(), query.unwrap_or_default()),
        body,
    )
}

fn expect(method: &str, path: &str, body: Json) -> (String, String, Json) {
    (method.to_owned(), path.to_owned(), body)
}

#[tokio::test]
async fn sends_a_push_notification() {
    let (server, activitysmith) = server(ok(
        json!({ "success": true, "notification_id": "ntf_1", "devices_notified": 2,
            "effective_channel_slugs": null, "timestamp": TIME, "a_new_field": {} }),
    ))
    .await;
    let sent = activitysmith
        .notifications
        .send(PushNotification::new("Deployed").message("Live"))
        .await
        .unwrap();

    assert_eq!(sent.notification_id.as_deref(), Some("ntf_1"));
    assert_eq!(sent.devices_notified, Some(2));
    assert_eq!(
        only_request(&server).await,
        expect(
            "POST",
            "/push-notification",
            json!({ "title": "Deployed", "message": "Live" })
        )
    );
}

#[tokio::test]
async fn replaces_and_dismisses_a_push_notification() {
    let body = json!({ "success": true, "notification_id": "ntf_1", "timestamp": TIME });
    let (server, activitysmith) = self::server(ok(body)).await;
    activitysmith
        .notifications
        .replace("ntf_1", PushNotificationReplacement::new("Recovered"))
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await,
        expect(
            "PUT",
            "/push-notification/ntf_1",
            json!({ "title": "Recovered" })
        )
    );

    let body = json!({ "success": true, "notification_id": "ntf_1", "dismissed_at": TIME });
    let (server, activitysmith) = self::server(ok(body)).await;
    activitysmith.notifications.dismiss("ntf_1").await.unwrap();
    assert_eq!(
        only_request(&server).await,
        expect("POST", "/push-notification/ntf_1/dismiss", Json::Null)
    );
}

#[tokio::test]
async fn streams_a_live_activity() {
    let body = json!({ "success": true, "operation": "started", "stream_key": "backup",
        "activity_id": null, "timestamp": TIME });
    let (server, activitysmith) = self::server(ok(body)).await;
    let state = ContentState::segmented_progress("Backup", 2, 3);
    let response = activitysmith
        .live_activities
        .stream("backup", state)
        .await
        .unwrap();
    assert_eq!(response.operation, "started");
    assert_eq!(
        only_request(&server).await,
        expect(
            "PUT",
            "/live-activity/stream/backup",
            json!({ "content_state": { "title": "Backup", "type": "segmented_progress",
                "number_of_steps": 3, "current_step": 2 } })
        )
    );

    let body = json!({ "success": true, "operation": "ended", "stream_key": "backup",
        "timestamp": TIME });
    let (server, activitysmith) = self::server(ok(body.clone())).await;
    activitysmith
        .live_activities
        .end_stream("backup")
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await,
        expect("DELETE", "/live-activity/stream/backup", Json::Null)
    );

    let (server, activitysmith) = self::server(ok(body)).await;
    activitysmith
        .live_activities
        .end_stream_with(
            "backup",
            ContentState::value("Backup", "Done").auto_dismiss_seconds(0),
        )
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await,
        expect(
            "DELETE",
            "/live-activity/stream/backup",
            json!({ "content_state": { "title": "Backup", "type": "value", "value": "Done",
                "auto_dismiss_seconds": 0 } })
        )
    );
}

#[tokio::test]
async fn starts_updates_and_ends_a_live_activity() {
    let body = json!({ "success": true, "activity_id": "act_1", "timestamp": TIME });
    let state = || ContentState::alert("Review", "Ready");
    let sent = json!({ "title": "Review", "type": "alert", "message": "Ready" });

    let (server, activitysmith) = self::server(ok(body.clone())).await;
    let started = activitysmith.live_activities.start(state()).await.unwrap();
    assert_eq!(started.activity_id, "act_1");
    assert_eq!(
        only_request(&server).await,
        expect(
            "POST",
            "/live-activity/start",
            json!({ "content_state": sent })
        )
    );

    let (server, activitysmith) = self::server(ok(body.clone())).await;
    activitysmith
        .live_activities
        .update(LiveActivityUpdate::new("act_1", state()))
        .await
        .unwrap();
    let expected = json!({ "activity_id": "act_1", "content_state": sent });
    assert_eq!(
        only_request(&server).await,
        expect("POST", "/live-activity/update", expected.clone())
    );

    let (server, activitysmith) = self::server(ok(body)).await;
    activitysmith
        .live_activities
        .end(LiveActivityEnd::new("act_1", state()))
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await,
        expect("POST", "/live-activity/end", expected)
    );
}

#[test]
fn relevance_score_is_sent_only_when_set() {
    let state = || ContentState::value("Deploy", "Live");
    let requests = |score: Option<f64>| {
        let mut start = LiveActivityStart::new(state());
        let mut update = LiveActivityUpdate::new("act_1", state());
        let mut stream = LiveActivityStream::new(state());
        if let Some(score) = score {
            start = start.relevance_score(score);
            update = update.relevance_score(score);
            stream = stream.relevance_score(score);
        }
        [
            serde_json::to_value(start).unwrap(),
            serde_json::to_value(update).unwrap(),
            serde_json::to_value(stream).unwrap(),
        ]
    };

    for score in [80.0, 0.0] {
        for request in requests(Some(score)) {
            assert_eq!(request["relevance_score"], json!(score), "{request}");
        }
    }
    for request in requests(None) {
        assert!(request.get("relevance_score").is_none(), "{request}");
    }
}

#[tokio::test]
async fn creates_and_updates_metrics() {
    let metric = json!({ "public_id": "m_1", "key": "mrr", "label": "MRR", "format": "currency",
        "currency_code": "USD", "unit": null, "unit_spacing": "space", "latest_value": null,
        "latest_value_at": null, "created_at": TIME, "updated_at": TIME });
    let (server, activitysmith) =
        self::server(ResponseTemplate::new(201).set_body_json(json!({ "metric": metric }))).await;
    let metric = activitysmith
        .metrics
        .create(
            "mrr",
            MetricDefinition::new()
                .label("MRR")
                .format(MetricFormat::Currency)
                .currency_code("USD"),
        )
        .await
        .unwrap();
    assert_eq!((metric.key.as_str(), metric.latest_value), ("mrr", None));
    assert_eq!(
        only_request(&server).await,
        expect(
            "PUT",
            "/metrics/mrr",
            json!({ "label": "MRR", "format": "currency", "currency_code": "USD" })
        )
    );

    for (value, expected) in [
        (MetricValueUpdate::from(12450), json!(12450)),
        (99.9.into(), json!(99.9)),
        ("healthy".into(), json!("healthy")),
    ] {
        let (server, activitysmith) = self::server(ok(json!({ "success": true }))).await;
        activitysmith.metrics.update("a.b", value).await.unwrap();
        assert_eq!(
            only_request(&server).await,
            expect("POST", "/metrics/a.b/value", json!({ "value": expected }))
        );
    }
}

#[tokio::test]
async fn sets_the_badge() {
    let body = json!({ "success": true, "badge": 3, "devices_updated": 1, "users_updated": 1,
        "effective_channel_slugs": null, "timestamp": TIME });
    let (server, activitysmith) = self::server(ok(body.clone())).await;
    activitysmith.badge_count(0).await.unwrap();
    assert_eq!(
        only_request(&server).await,
        expect("POST", "/badge", json!({ "badge": 0 }))
    );

    let (server, activitysmith) = self::server(ok(body)).await;
    activitysmith
        .badge_count_for_channels(3, ["sales"])
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await,
        expect(
            "POST",
            "/badge",
            json!({ "badge": 3, "target": { "channels": ["sales"] } })
        )
    );
}

#[tokio::test]
async fn lists_devices() {
    let body = json!({ "devices": [], "meta": { "total": 0, "limit": 100, "offset": 0,
        "has_more": false, "next_offset": null, "include_inactive": false } });
    let (server, activitysmith) = self::server(ok(body.clone())).await;
    let list = activitysmith
        .devices
        .list(DeviceListOptions::new())
        .await
        .unwrap();
    assert!(list.devices.is_empty());
    assert_eq!(
        only_request(&server).await,
        expect("GET", "/account/devices", Json::Null)
    );

    let (server, activitysmith) = self::server(ok(body)).await;
    let options = DeviceListOptions::new()
        .limit(10)
        .offset(20)
        .include_inactive();
    activitysmith.devices.list(options).await.unwrap();
    assert_eq!(
        only_request(&server).await,
        expect(
            "GET",
            "/account/devices?limit=10&offset=20&include_inactive=true",
            Json::Null
        )
    );
}

#[tokio::test]
async fn api_errors_keep_the_whole_answer() {
    let body = json!({ "error": "trial_expired", "message": "Your trial ended.",
        "upgrade_url": "https://activitysmith.com/app/billing" });
    let (_server, activitysmith) =
        self::server(ResponseTemplate::new(402).set_body_json(body)).await;
    let error = activitysmith.badge_count(1).await.unwrap_err();
    let api = error.api().unwrap();

    assert_eq!((api.status, api.error.as_str()), (402, "trial_expired"));
    assert_eq!(
        api.body["upgrade_url"],
        "https://activitysmith.com/app/billing"
    );
    assert!(!api.is_rate_limited());
    assert_eq!(
        error.to_string(),
        "ActivitySmith answered 402: Your trial ended."
    );
}

#[tokio::test]
async fn errors_without_json_are_still_api_errors() {
    let response = ResponseTemplate::new(429).set_body_string("<html>slow down</html>");
    let (_server, activitysmith) = self::server(response).await;
    let error = activitysmith.badge_count(1).await.unwrap_err();

    assert!(error.api().unwrap().is_rate_limited());
    assert_eq!(error.to_string(), "ActivitySmith answered 429");
}

#[tokio::test]
async fn redirects_are_not_followed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/badge"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/elsewhere"))
        .mount(&server)
        .await;
    let activitysmith = ActivitySmith::builder("test_key")
        .base_url(server.uri())
        .build()
        .unwrap();
    let error = activitysmith.badge_count(1).await.unwrap_err();

    assert_eq!(error.api().unwrap().status, 307);
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn invalid_requests_are_not_sent() {
    let (server, activitysmith) = self::server(ok(json!({}))).await;
    let notifications = &activitysmith.notifications;
    let action = PushNotificationAction::open_url("Open", "https://example.com");
    let errors = [
        notifications
            .send(
                PushNotification::new("Both")
                    .media("https://example.com/a.png")
                    .action(action),
            )
            .await
            .unwrap_err(),
        notifications.dismiss("").await.unwrap_err(),
        notifications.dismiss("..").await.unwrap_err(),
        activitysmith
            .metrics
            .update("cpu", f64::NAN)
            .await
            .unwrap_err(),
        activitysmith
            .live_activities
            .stream("cpu", ContentState::progress("CPU", f64::INFINITY))
            .await
            .unwrap_err(),
    ];

    for error in errors {
        assert!(matches!(error, Error::InvalidRequest(_)), "{error:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unreachable_server_is_a_transport_error() {
    let activitysmith = ActivitySmith::builder("test_key")
        .base_url("http://127.0.0.1:1")
        .build()
        .unwrap();

    assert!(matches!(
        activitysmith.badge_count(1).await,
        Err(Error::Transport(_))
    ));
}

#[test]
fn an_empty_api_key_is_refused() {
    for key in ["", "  \n"] {
        assert!(matches!(ActivitySmith::new(key), Err(Error::MissingApiKey)));
    }
}

#[test]
fn debug_output_hides_the_api_key() {
    let builder = ActivitySmith::builder("secret_key");
    assert!(!format!("{builder:?}").contains("secret_key"));
    assert!(!format!("{:?}", builder.build().unwrap()).contains("secret_key"));
}

#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<Request>>>);

impl Transport for Recorder {
    fn send(&self, request: Request) -> TransportFuture<'_> {
        Box::pin(async move {
            assert!(!format!("{request:?}").contains("test_key"));
            self.0.lock().unwrap().push(request);
            Ok(Response::new(500, "{}").with_source(std::io::Error::other("from the client")))
        })
    }
}

#[tokio::test]
async fn a_custom_transport_sends_the_requests() {
    let recorder = Recorder::default();
    let activitysmith = ActivitySmith::builder("test_key")
        .transport(recorder.clone())
        .build()
        .unwrap();
    let error = activitysmith.badge_count(1).await.unwrap_err();

    assert_eq!(
        recorder.0.lock().unwrap()[0].url,
        "https://activitysmith.com/api/badge"
    );
    let source = std::error::Error::source(&error).unwrap();
    assert_eq!(source.to_string(), "from the client");
}
