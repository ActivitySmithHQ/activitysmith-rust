//! Runs the package inside a Laravel application.

use activitysmith_laravel::activitysmith::{
    ActivityMetric, ApiError, Error, MetadataValue, PushNotificationAction, Value,
};
use activitysmith_laravel::{
    ActivitySmith, ActivitySmithServiceProvider, ContentState, LiveActivityChannel,
    LiveActivityMessage, LiveActivityStream, PushNotification, PushNotificationChannel, Recipients,
};
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

const TIME: &str = "2026-12-02T08:00:00.000Z";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("ACTIVITYSMITH_API_KEY", "test_key")])
        .with_providers(|providers| {
            providers.add(ActivitySmithServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/badge", badge);
            });
        })
}

async fn badge(activitysmith: Inject<ActivitySmith>) -> laravel::Result<String> {
    let response = activitysmith.badge_count(8333).await?;

    Ok(response.badge.to_string())
}

fn create() -> Application {
    configure().create()
}

#[derive(Clone, Serialize, Deserialize)]
struct Team {
    channel: Option<String>,
    muted: bool,
}

impl Team {
    fn recipients(&self) -> Option<Recipients> {
        match &self.channel {
            _ if self.muted => None,
            Some(channel) => Some(Recipients::channels([channel])),
            None => Some(Recipients::everyone()),
        }
    }
}

const EVERYONE: Team = Team {
    channel: None,
    muted: false,
};

impl Receives<PushNotificationChannel> for Team {
    fn route(&self) -> Option<Recipients> {
        self.recipients()
    }
}

impl Receives<LiveActivityChannel> for Team {
    fn route(&self) -> Option<Recipients> {
        self.recipients()
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct SubscriptionStarted {
    amount: u32,
}

#[laravel::notification]
impl SubscriptionStarted {
    #[via(PushNotificationChannel)]
    fn push_notification(&self, _team: &Team) -> PushNotification {
        PushNotification::new("New subscription 💸")
            .metadata("amount", self.amount)
            .metadata("growth", 0.18)
            .metadata("trial", false)
            .channels(["from-message"])
    }
}

struct BackupRan {
    done: bool,
}

#[laravel::notification]
impl BackupRan {
    #[via(LiveActivityChannel)]
    fn live_activity(&self, _team: &Team) -> LiveActivityMessage {
        if self.done {
            LiveActivityMessage::end("backup")
        } else {
            LiveActivityMessage::stream("backup", ContentState::progress("Backup", 62.5))
        }
    }
}

fn sent(notification_id: &str) -> Json {
    json!({ "success": true, "notification_id": notification_id, "timestamp": TIME })
}

#[laravel::test(app = create)]
async fn notifications_reach_the_api(_app: Application) {
    let http = client::fake().with("activitysmith.com/api/push-notification", sent("ntf_1"));
    notification::to(&EVERYONE)
        .send(SubscriptionStarted { amount: 29 })
        .await
        .unwrap();

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let version = env!("CARGO_PKG_VERSION");
        request.url() == "https://activitysmith.com/api/push-notification"
            && request.method() == laravel::http::Method::POST
            && request.has_header("authorization", "Bearer test_key")
            && request.has_header("x-activitysmith-sdk", &format!("laravel-v{version}"))
            && request.has_header("user-agent", &format!("activitysmith-laravel/{version}"))
            && request.headers().get_all("content-type").iter().count() == 1
            && request.json::<Json>().unwrap()
                == json!({
                    "title": "New subscription 💸",
                    "metadata": { "amount": 29, "growth": 0.18, "trial": false },
                    "target": { "channels": ["from-message"] },
                })
    });
}

#[laravel::test(app = create)]
async fn queued_notifications_keep_their_numbers(_app: Application) {
    let http = client::fake().with("*", sent("ntf_1"));
    notification::to(&EVERYONE)
        .queue(SubscriptionStarted { amount: 29 })
        .await
        .unwrap();

    http.assert_sent(|request| {
        request.json::<Json>().unwrap()["metadata"]
            == json!({ "amount": 29, "growth": 0.18, "trial": false })
    });
}

#[laravel::test(app = create)]
async fn routes_choose_the_recipients(_app: Application) {
    let http = client::fake().with("*", sent("ntf_1"));
    let muted = Team {
        muted: true,
        ..EVERYONE
    };
    notification::to(&muted)
        .send(SubscriptionStarted { amount: 29 })
        .await
        .unwrap();
    http.assert_sent_count(0);

    let sales = Team {
        channel: Some("sales".to_owned()),
        ..EVERYONE
    };
    notification::to(&sales)
        .send(SubscriptionStarted { amount: 29 })
        .await
        .unwrap();
    http.assert_sent(|request| {
        request.json::<Json>().unwrap()["target"] == json!({ "channels": ["sales"] })
    });
}

#[laravel::test(app = create)]
async fn live_activities_stream_and_end(_app: Application) {
    let http = client::fake().with(
        "*",
        json!({ "success": true, "operation": "ended", "stream_key": "backup", "timestamp": TIME }),
    );
    for done in [false, true] {
        notification::to(&EVERYONE)
            .queue(BackupRan { done })
            .await
            .unwrap();
    }

    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.method() == laravel::http::Method::PUT
            && request.url() == "https://activitysmith.com/api/live-activity/stream/backup"
            && request.json::<Json>().unwrap()
                == json!({ "content_state": {
                    "title": "Backup", "type": "progress", "percentage": 62.5 } })
    });
    http.assert_sent(|request| {
        request.method() == laravel::http::Method::DELETE && request.body().is_empty()
    });
}

#[laravel::test(app = create)]
async fn fakes_show_the_built_message(_app: Application) {
    let notifications = notification::fake();
    notification::to(&EVERYONE)
        .send(SubscriptionStarted { amount: 29 })
        .await
        .unwrap();

    notifications.assert_sent_to_where::<SubscriptionStarted>(&EVERYONE, |sent| {
        sent.message::<PushNotificationChannel>()
            .is_some_and(|message| message.title == "New subscription 💸")
    });
}

#[laravel::test(app = create)]
async fn handlers_can_inject_the_client(app: Application) {
    let _http = client::fake().with(
        "activitysmith.com/api/badge",
        json!({ "success": true, "badge": 8333, "devices_updated": 1, "users_updated": 1,
            "effective_channel_slugs": null, "timestamp": TIME }),
    );

    let response = app.get("/badge").await;
    response.assert_ok();
    assert_eq!(response.text(), "8333");
}

async fn refusal(status: u16) -> laravel::Error {
    let _http = client::fake().with(
        "*",
        client::response()
            .status(status)
            .json(json!({ "error": "No recipients", "message": "Pair a device first." })),
    );

    notification::to(&EVERYONE)
        .send(SubscriptionStarted { amount: 29 })
        .await
        .unwrap_err()
}

#[laravel::test(app = create)]
async fn the_queue_can_tell_a_refusal_from_an_outage(_app: Application) {
    for (status, permanent) in [(402, true), (422, true), (429, false), (503, false)] {
        let error = refusal(status).await;
        let source = error
            .chain()
            .find_map(|source| source.downcast_ref::<client::Error>())
            .expect("the HTTP client's error is in the chain");
        assert_eq!(source.is_permanent(), permanent, "{status}");

        let api: &ApiError = error.downcast_ref::<Error>().unwrap().api().unwrap();
        assert_eq!(
            (api.status, &*api.message),
            (status, "Pair a device first.")
        );
    }
}

#[laravel::test(app = create)]
async fn invalid_messages_fail_before_they_are_sent(_app: Application) {
    struct Invalid;

    #[laravel::notification]
    impl Invalid {
        #[via(PushNotificationChannel)]
        fn push_notification(&self, _team: &Team) -> PushNotification {
            PushNotification::new("Both")
                .media("https://example.com/a.png")
                .action(PushNotificationAction::open_url(
                    "Open",
                    "https://example.com",
                ))
        }
    }

    let http = client::fake();
    let error = notification::to(&EVERYONE).send(Invalid).await.unwrap_err();

    assert!(
        error
            .to_string()
            .contains("media cannot be combined with actions")
    );
    http.assert_sent_count(0);
}

#[laravel::test]
async fn a_missing_api_key_only_fails_the_send() {
    async fn key_error() -> String {
        match activitysmith_laravel::client().await {
            Ok(_) => "no error".to_owned(),
            Err(error) => error.to_string(),
        }
    }

    for envs in [vec![], vec![("ACTIVITYSMITH_API_KEY", "")]] {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs(envs)
            .with_providers(|providers| {
                providers.add(ActivitySmithServiceProvider);
            })
            .with_routing(|routing, _| {
                routing.web(|route| {
                    route.get("/key-error", key_error);
                });
            })
            .create();
        let response = app.get("/key-error").await;

        response.assert_ok();
        let text = response.text();
        assert!(text.contains("set `ACTIVITYSMITH_API_KEY`"), "{text}");
    }
}

/// `laravel-rust` turns on `serde_json`'s `arbitrary_precision`, which changes how numbers are
/// read.
#[test]
fn messages_survive_the_queue_payload() {
    let push = PushNotification::new("Numbers")
        .metadata("integer", -3)
        .metadata("float", 0.1)
        .metadata("text", "3")
        .payload(json!({ "nested": { "value": 1.5 } }));
    let stats = ContentState::stats(
        "Sales",
        [
            ActivityMetric::new("Orders", 37),
            ActivityMetric::new("Rate", 4.8),
            ActivityMetric::new("Revenue", "$2,430.00"),
        ],
    );
    let stream = LiveActivityStream::new(stats).metadata("records", 1200);
    let messages = [
        LiveActivityMessage::stream("sales", stream),
        LiveActivityMessage::stream("import", ContentState::progress_of("Import", 340, 1200)),
        LiveActivityMessage::end_with("sales", ContentState::value("Sales", 99.9)),
        LiveActivityMessage::end("sales"),
    ];

    let json = serde_json::to_string(&push).unwrap();
    let read: PushNotification = serde_json::from_str(&json).unwrap();
    assert_eq!(read, push);
    assert_eq!(read.metadata.unwrap()["float"], MetadataValue::Float(0.1));
    for message in messages {
        let text = serde_json::to_string(&message).unwrap();
        assert_eq!(
            serde_json::from_str::<LiveActivityMessage>(&text).unwrap(),
            message
        );
        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(
            serde_json::from_value::<LiveActivityMessage>(value).unwrap(),
            message
        );
    }
    assert_eq!(
        serde_json::from_str::<Value>("37").unwrap(),
        Value::Integer(37)
    );
}
