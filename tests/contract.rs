//! Compares the SDK with the API contract in `tests/spec/openapi.json`.
//!
//! When the contract gains an operation or a field, these tests fail until the SDK has it.

use std::collections::BTreeSet;
use std::time::{Duration, UNIX_EPOCH};

use activitysmith::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value as Json, json};

/// Documented operations that get no SDK method, as in the other ActivitySmith SDKs. Keep this in
/// sync with `SKIPPED_OPERATIONS` in sdk-tooling. A listed operation may be missing from the spec.
const SKIPPED: [&str; 8] = [
    "cancelApproval",
    "getAccount",
    "getApproval",
    "listLiveActivities",
    "pauseLiveActivityStream",
    "requestApproval",
    "resumeLiveActivityStream",
    "uploadApprovalScreenshot",
];

/// Every operation that the SDK has a method for. `tests/client.rs` calls each of them.
const COVERED: [&str; 15] = [
    "cancelScheduledSend",
    "dismissPushNotification",
    "endLiveActivity",
    "endLiveActivityStream",
    "getScheduledSend",
    "listAccountDevices",
    "listScheduledSends",
    "reconcileLiveActivityStream",
    "replacePushNotification",
    "sendPushNotification",
    "startLiveActivity",
    "updateAppIconBadgeCount",
    "updateLiveActivity",
    "updateMetricValue",
    "upsertMetric",
];

fn spec() -> Json {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/spec/openapi.json");

    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn names(value: &Json) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

fn properties(spec: &Json, schema: &str) -> BTreeSet<String> {
    names(&spec["components"]["schemas"][schema]["properties"])
}

/// The request has every field of the schema, under its exact name, with a valid value.
fn assert_request(schema: &str, request: &impl Serialize, left_out: &[&str]) -> Json {
    let spec = spec();
    let request = serde_json::to_value(request).unwrap();
    let mut expected = properties(&spec, schema);
    for name in left_out {
        assert!(expected.remove(*name), "{schema} has no {name}");
    }
    assert_eq!(names(&request), expected, "{schema}");
    assert_valid(&spec, schema, &request);

    request
}

fn assert_valid(spec: &Json, schema: &str, request: &Json) {
    let schema = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$ref": format!("#/components/schemas/{schema}"),
        "components": spec["components"],
    });
    let validator = jsonschema::validator_for(&schema).unwrap();
    let errors: Vec<_> = validator
        .iter_errors(request)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?} in {request}");
}

/// The response type keeps every field that the schema has.
fn assert_response<T: Serialize + DeserializeOwned>(schema: &str) {
    let spec = spec();
    let sample = sample(&spec, &spec["components"]["schemas"][schema]);
    let response: T = serde_json::from_value(sample.clone())
        .unwrap_or_else(|error| panic!("{schema}: {error} in {sample}"));
    let mut sample = sample;
    for (name, field) in spec["components"]["schemas"][schema]["properties"]
        .as_object()
        .unwrap()
    {
        if field["deprecated"] == true {
            sample.as_object_mut().unwrap().remove(name);
        }
    }
    assert_eq!(serde_json::to_value(response).unwrap(), sample, "{schema}");
}

/// A value for a response schema, with every field set.
fn sample(spec: &Json, schema: &Json) -> Json {
    if let Some(reference) = schema["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap();
        return sample(spec, &spec["components"]["schemas"][name]);
    }
    if let Some(value) = schema["enum"].get(0) {
        return value.clone();
    }
    let kind = schema["type"].as_str().or(schema["type"][0].as_str());
    match kind {
        Some("object") if schema["properties"].is_object() => {
            let fields = schema["properties"].as_object().unwrap().iter();
            Json::Object(
                fields
                    .map(|(name, field)| (name.clone(), sample(spec, field)))
                    .collect::<Map<_, _>>(),
            )
        }
        Some("object") => json!({ "key": sample(spec, &schema["additionalProperties"]) }),
        Some("array") => json!([sample(spec, &schema["items"])]),
        Some("integer") => json!(3),
        Some("boolean") => json!(true),
        Some("string") if schema["format"] == "date-time" => json!("2026-12-02T08:00:00.000Z"),
        Some("string") => json!("text"),
        // `latest_value` is a number or text.
        None => json!(99.9),
        other => panic!("no sample for {other:?}"),
    }
}

#[test]
fn every_operation_is_covered() {
    let spec = spec();
    let operations: BTreeSet<_> = spec["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|path| path.as_object().unwrap().values())
        .filter_map(|operation| operation["operationId"].as_str())
        .filter(|operation| !SKIPPED.contains(operation))
        .collect();

    assert_eq!(operations, BTreeSet::from(COVERED));
}

#[test]
fn enums_match() {
    let spec = spec();
    let schemas = &spec["components"]["schemas"];
    let json = |values: &[&dyn erased::Json]| -> BTreeSet<String> {
        values.iter().map(|value| value.name()).collect()
    };
    let expected = |schema: &Json| -> BTreeSet<String> {
        schema["enum"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap().to_owned())
            .collect()
    };

    use Color::*;
    assert_eq!(
        json(&[
            &Lime, &Green, &Cyan, &Blue, &Purple, &Magenta, &Red, &Orange, &Yellow, &Gray
        ]),
        expected(&schemas["LiveActivityColor"]),
    );
    assert_eq!(
        json(&[
            &LiveActivityType::Value,
            &LiveActivityType::Stats,
            &LiveActivityType::Alert,
            &LiveActivityType::Metrics,
            &LiveActivityType::SegmentedProgress,
            &LiveActivityType::Progress,
            &LiveActivityType::Timer,
        ]),
        expected(&schemas["ContentStateStart"]["properties"]["type"]),
    );
    assert_eq!(
        json(&[
            &InterruptionLevel::Passive,
            &InterruptionLevel::Active,
            &InterruptionLevel::TimeSensitive,
        ]),
        expected(&schemas["PushInterruptionLevel"]),
    );
    for schema in ["PushNotificationActionType", "LiveActivityActionType"] {
        assert_eq!(
            json(&[&ActionType::OpenUrl, &ActionType::Webhook]),
            expected(&schemas[schema]),
        );
    }
    for schema in ["PushNotificationWebhookMethod", "LiveActivityWebhookMethod"] {
        assert_eq!(
            json(&[&WebhookMethod::Get, &WebhookMethod::Post]),
            expected(&schemas[schema]),
        );
    }
    let definition = &schemas["MetricUpsertRequest"]["properties"];
    assert_eq!(
        json(&[
            &MetricFormat::Number,
            &MetricFormat::Currency,
            &MetricFormat::Percent,
            &MetricFormat::Unit,
            &MetricFormat::String,
        ]),
        expected(&definition["format"]),
    );
    assert_eq!(
        json(&[&UnitSpacing::None, &UnitSpacing::Space]),
        expected(&definition["unit_spacing"]),
    );

    use ScheduledSendKind as Kind;
    use ScheduledSendStatus as Status;
    let statuses = [
        Status::Scheduled,
        Status::Sending,
        Status::Sent,
        Status::Failed,
        Status::Cancelled,
    ];
    let kinds = [
        Kind::PushNotification,
        Kind::LiveActivityStreamSet,
        Kind::LiveActivityStreamEnd,
    ];
    let parameters = spec["paths"]["/scheduled"]["get"]["parameters"]
        .as_array()
        .unwrap();
    let parameter = |name: &str| {
        &parameters
            .iter()
            .find(|parameter| parameter["name"] == name)
            .unwrap()["schema"]
    };
    for schema in [
        &schemas["ScheduledSend"]["properties"]["status"],
        parameter("status"),
    ] {
        assert_eq!(
            json(&statuses.each_ref().map(|value| value as &dyn erased::Json)),
            expected(schema),
        );
    }
    for schema in [
        &schemas["ScheduledSend"]["properties"]["kind"],
        parameter("kind"),
    ] {
        assert_eq!(
            json(&kinds.each_ref().map(|value| value as &dyn erased::Json)),
            expected(schema),
        );
    }
    // The query string uses `as_str`, so it must match the JSON names.
    for status in statuses {
        assert_eq!(status.as_str(), erased::Json::name(&status));
    }
    for kind in kinds {
        assert_eq!(kind.as_str(), erased::Json::name(&kind));
    }
}

mod erased {
    /// The JSON text of a unit enum variant.
    pub trait Json {
        fn name(&self) -> String;
    }

    impl<T: serde::Serialize> Json for T {
        fn name(&self) -> String {
            serde_json::to_value(self)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        }
    }
}

fn push_actions() -> [PushNotificationAction; 2] {
    [
        PushNotificationAction::open_url("Open CRM", "https://crm.example.com/cus_1"),
        PushNotificationAction::webhook("Start", "https://hooks.example.com/start")
            .method(WebhookMethod::Post)
            .body(json!({ "plan": "pro" })),
    ]
}

#[test]
fn push_notifications_match() {
    let [open, webhook] = push_actions();
    let mut notification = PushNotification::new("New subscription 💸")
        .message("Customer upgraded to Pro plan")
        .subtitle("Billing")
        .icon("https://example.com/icon.png")
        .interruption_level(InterruptionLevel::TimeSensitive)
        .media("https://example.com/chart.png")
        .redirection("spotify:track:6rqhFgbbKwnb9MLmUQDhG6")
        .payload(json!({ "id": 1 }))
        .badge(3)
        .sound("coin")
        .channels(["sales"])
        .tags(["user:382"])
        .metadata("amount", 29)
        .metadata("ratio", 0.5)
        .metadata("trial", false)
        .metadata("plan", "Pro")
        .send_at(UNIX_EPOCH + Duration::from_secs(1_798_966_800));
    // The API refuses media with actions, and `send_at` with `send_in_seconds`, so set both only
    // to compare the fields.
    notification.actions = Some(vec![open.clone(), webhook.clone()]);
    notification.send_in_seconds = Some(300);
    let request = assert_request("PushNotificationRequest", &notification, &[]);
    assert_eq!(request["send_at"], "2027-01-03T09:00:00.000Z");
    assert_eq!(request["target"], json!({ "channels": ["sales"] }));
    assert_eq!(
        request["metadata"],
        json!({ "amount": 29, "ratio": 0.5, "trial": false, "plan": "Pro" })
    );
    assert!(matches!(
        notification.validate(),
        Err(Error::InvalidRequest(_))
    ));
    let timing = PushNotification::new("Standup")
        .send_at(UNIX_EPOCH)
        .send_in_seconds(300);
    assert!(matches!(timing.validate(), Err(Error::InvalidRequest(_))));

    let mut replacement = PushNotificationReplacement::new("Recovered")
        .message("Back to normal")
        .subtitle("checkout-api")
        .icon("https://example.com/icon.png")
        .media("https://example.com/chart.png")
        .redirection("https://example.com")
        .payload(json!({ "id": 1 }))
        .badge(0)
        .tags(["incident"])
        .metadata("id", "inc_1");
    replacement.actions = Some(vec![open, webhook.clone()]);
    assert_request("PushNotificationReplaceRequest", &replacement, &[]);
    assert_request("PushNotificationAction", &webhook, &[]);
}

#[test]
fn targets_match() {
    // A target names Channels or team members, not both, so each leaves the other out.
    assert_request("ChannelTarget", &Target::channels(["sales"]), &["users"]);
    assert_request(
        "ChannelTarget",
        &Target::users(["alex@example.com"]),
        &["channels"],
    );

    let notification = PushNotification::new("Northwind is yours")
        .message("Wants a demo for 25 people.")
        .users(["alex@example.com", "maria@example.com"])
        .send_in_seconds(300);
    let request = serde_json::to_value(&notification).unwrap();
    assert_valid(&spec(), "PushNotificationRequest", &request);
    assert_eq!(
        request["target"],
        json!({ "users": ["alex@example.com", "maria@example.com"] })
    );
}

/// Every field of a content state, whatever its type.
fn full_state() -> ContentState {
    let time = UNIX_EPOCH + Duration::from_secs(1_795_050_000);
    let mut state = ContentState::timer("Everything")
        .subtitle("subtitle")
        .icon(Icon::new("server.rack").color(Color::Blue))
        .badge(Badge::new("S3").color(Color::Cyan))
        .color(Color::Green)
        .step_color(Color::Red)
        .step_colors([Color::Green, Color::Lime])
        .duration_seconds(300)
        .timer_start_at(time)
        .timer_end_at(time + Duration::from_secs(60))
        .count_up()
        .running(true)
        .auto_dismiss_seconds(30)
        .auto_dismiss_minutes(1);
    state.number_of_steps = Some(3);
    state.current_step = Some(2);
    state.percentage = Some(42.5);
    state.value = Some(12.into());
    state.upper_limit = Some(100.0);
    state.message = Some("message".to_owned());
    state.metrics = Some(vec![
        ActivityMetric::new("CPU", 9).unit("%").color(Color::Blue),
    ]);

    state
}

#[test]
fn content_states_match() {
    let state = full_state();
    assert_request("StreamContentState", &state, &[]);
    assert_request("ActivityMetric", &state.metrics.as_ref().unwrap()[0], &[]);
    assert_request("LiveActivityAlertIcon", &state.icon, &[]);
    assert_request("LiveActivityAlertBadge", &state.badge, &[]);

    // The other requests accept some of the same fields.
    let mut state = full_state();
    state.auto_dismiss_seconds = None;
    state.auto_dismiss_minutes = None;
    assert_request("ContentStateStart", &state, &[]);
    assert_request("ContentStateUpdate", &state, &[]);
    state.auto_dismiss_minutes = Some(1);
    state.timer_start_at = None;
    state.timer_end_at = None;
    assert_request("ContentStateEnd", &state, &[]);
}

#[test]
fn every_live_activity_type_is_valid_everywhere() {
    let spec = spec();
    for state in [
        ContentState::value("Revenue", "$1,240"),
        ContentState::stats("Sales", [ActivityMetric::new("Orders", "37")]),
        ContentState::alert("Reactivation", "Lumen came back"),
        ContentState::metrics("Server", [ActivityMetric::new("CPU", 9).unit("%")]),
        ContentState::segmented_progress("Backup", 2, 3),
        ContentState::progress("Reindex", 42),
        ContentState::progress_of("Import", 340, 1200),
        ContentState::timer("Benchmark").duration_seconds(300),
    ] {
        let state = serde_json::to_value(state).unwrap();
        for schema in [
            "ContentStateStart",
            "ContentStateUpdate",
            "ContentStateEnd",
            "StreamContentState",
        ] {
            assert_valid(&spec, schema, &state);
        }
    }
}

#[test]
fn live_activity_requests_match() {
    let state = || ContentState::progress("Reindex", 42);
    let open = LiveActivityAction::open_url("Open", "claude://code").dismiss_after_action();
    let webhook = LiveActivityAction::webhook("Pause", "https://ops.example.com/pause")
        .method(WebhookMethod::Get)
        .body(json!({ "job_id": 1 }));
    let mut everything = webhook.clone();
    everything.dismiss_after_action = Some(false);
    assert_request("LiveActivityAction", &everything, &[]);
    let alert = Alert::new("Started", "Reindexing");
    assert_request("AlertPayload", &alert, &[]);

    // `channels` is a shorter form of `target.channels`, which the SDK always sends. The API
    // refuses `send_at` with `send_in_seconds`, so set both only to compare the fields.
    assert_request(
        "LiveActivityStreamRequest",
        &LiveActivityStream::new(state())
            .action(open.clone())
            .secondary_action(webhook.clone())
            .alert(alert.clone())
            .channels(["ops"])
            .sound("glitch")
            .relevance_score(80)
            .tags(["search"])
            .metadata("records", 1200)
            .send_at(UNIX_EPOCH)
            .send_in_seconds(300),
        &["channels"],
    );
    assert_request(
        "LiveActivityStreamDeleteRequest",
        &LiveActivityStreamEnd::new()
            .content_state(state().auto_dismiss_seconds(0))
            .action(open.clone())
            .secondary_action(webhook.clone())
            .alert(alert.clone())
            .sound("chime")
            .tags(["search"])
            .metadata("records", 1200)
            .send_at(UNIX_EPOCH)
            .send_in_seconds(300),
        &[],
    );
    assert_request(
        "LiveActivityStartRequest",
        &LiveActivityStart::new(state())
            .action(open.clone())
            .secondary_action(webhook.clone())
            .alert(alert)
            .channels(["ops"])
            .sound("chime")
            .relevance_score(80)
            .tags(["search"])
            .metadata("records", 1200),
        &[],
    );
    assert_request(
        "LiveActivityUpdateRequest",
        &LiveActivityUpdate::new("act_1", state())
            .action(open.clone())
            .secondary_action(webhook.clone())
            .sound("chime")
            .relevance_score(0)
            .tags(["search"])
            .metadata("records", 1200),
        &[],
    );
    assert_request(
        "LiveActivityEndRequest",
        &LiveActivityEnd::new("act_1", state())
            .action(open)
            .secondary_action(webhook)
            .sound("chime")
            .tags(["search"])
            .metadata("records", 1200),
        &[],
    );
}

#[test]
fn clearing_differs_from_leaving_out() {
    let state = || ContentState::progress("Import", 60);
    let cleared = LiveActivityUpdate::new("act_1", state())
        .clear_tags()
        .clear_metadata();
    let cleared = serde_json::to_value(cleared).unwrap();
    assert_eq!(cleared["tags"], json!([]));
    assert_eq!(cleared["metadata"], json!({}));

    let kept = serde_json::to_value(LiveActivityUpdate::new("act_1", state())).unwrap();
    assert!(kept.get("tags").is_none() && kept.get("metadata").is_none());
}

#[test]
fn metric_requests_match() {
    assert_request(
        "MetricUpsertRequest",
        &MetricDefinition::new()
            .label("Latency")
            .format(MetricFormat::Unit)
            .currency_code("USD")
            .unit("ms")
            .unit_spacing(UnitSpacing::None),
        &[],
    );
    assert_request(
        "MetricValueUpdateRequest",
        &MetricValueUpdate::new(99.9).measured_at(UNIX_EPOCH),
        &[],
    );
}

#[test]
fn responses_match() {
    assert_response::<PushNotificationResponse>("PushNotificationResponse");
    assert_response::<PushNotificationReplaceResponse>("PushNotificationReplaceResponse");
    assert_response::<PushNotificationDismissResponse>("PushNotificationDismissResponse");
    assert_response::<LiveActivityStartResponse>("LiveActivityStartResponse");
    assert_response::<LiveActivityUpdateResponse>("LiveActivityUpdateResponse");
    assert_response::<LiveActivityEndResponse>("LiveActivityEndResponse");
    assert_response::<LiveActivityStreamResponse>("LiveActivityStreamPutResponse");
    assert_response::<LiveActivityStreamEndResponse>("LiveActivityStreamDeleteResponse");
    assert_response::<BadgeCountResponse>("AppIconBadgeCountUpdateResponse");
    assert_response::<Metric>("Metric");
    assert_response::<MetricValueUpdateResponse>("MetricValueUpdateResponse");
    assert_response::<DeviceList>("AccountDeviceListResponse");
    assert_response::<ScheduledSendAcceptedResponse>("ScheduledSendAcceptedResponse");
    assert_response::<ScheduledSend>("ScheduledSend");
    assert_response::<ScheduledSendDetail>("ScheduledSendDetailResponse");
    assert_response::<ScheduledSendCancelResponse>("ScheduledSendCancelResponse");
    assert_response::<ScheduledSendList>("ScheduledSendListResponse");
}
