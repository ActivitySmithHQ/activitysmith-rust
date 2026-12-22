# ActivitySmith Rust SDK

[Documentation](https://activitysmith.com/docs/sdks/rust)

## Installation

Install the ActivitySmith Rust SDK with Cargo:

```bash
cargo add activitysmith
```

## Quickstart

1. [Create an API key](https://activitysmith.com/app/keys)
2. Pass the API key into `ActivitySmith::new`.

```rust
use activitysmith::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("ACTIVITYSMITH_API_KEY")?;
    let activitysmith = ActivitySmith::new(api_key)?;

    let notification = PushNotification::new("Hello from Rust 🦀");
    activitysmith.notifications.send(notification).await?;

    Ok(())
}
```

The examples use `tokio` and `serde_json`. The ones below run in an async function that returns a `Result`, with these imports:

```rust
use activitysmith::*;
use serde_json::json;
```

Building with Laravel Rust? Use the [Laravel Rust SDK](https://activitysmith.com/docs/sdks/laravel-rust), which adds notification channels and works with Laravel's test fakes.

## Push Notifications

### Send a Push Notification

Send an immediate notification for a completed task or event.

![Push Notification example for a new subscription event](https://cdn.activitysmith.com/features/new-subscription-push-notification.png)

```rust
let notification = PushNotification::new("New subscription 💸")
    .message("Customer upgraded to Pro plan");

activitysmith.notifications.send(notification).await?;
```

### Custom Push Notification Icons

![Push Notifications with custom icons](https://cdn.activitysmith.com/features/push-notifications-with-custom-icons.png)

Set `icon` to a publicly accessible HTTPS image URL to show a logo or avatar alongside a smaller ActivitySmith app icon. Host the image anywhere, such as on your own website or CDN. With a custom icon, iOS may omit the subtitle from the notification.

```rust
let notification = PushNotification::new("MRR just crossed $10,000 🎉")
    .message("Up 18% this month from 31 new subscriptions.")
    .icon("https://example.com/icons/stripe.png");

activitysmith.notifications.send(notification).await?;
```

### Rich Push Notifications with Media

![Rich Push Notification with image](https://cdn.activitysmith.com/features/rich-push-notification-with-image-v2.png)

```rust
let notification = PushNotification::new("Homepage ready")
    .message("Your agent finished the redesign.")
    .media("https://cdn.example.com/homepage-v2.png");

activitysmith.notifications.send(notification).await?;
```

Attach images, videos, or audio to your Push Notifications. Press and hold the notification to preview the media.

![Rich Push Notification with audio](https://cdn.activitysmith.com/features/rich-push-notification-with-audio-v2.png)

What will work:

- direct image URL: `.jpg`, `.png`, `.gif`, etc.
- direct audio file URL: `.mp3`, `.m4a`, etc.
- direct video file URL: `.mp4`, `.mov`, etc.
- URL that responds with a proper media `Content-Type`, even if the path has no extension

`media` cannot be combined with `action`.

### Push Notifications with Redirection

Open a web page, run an iOS Shortcut, or open an app when someone taps the notification. `redirection` supports:

- **HTTP/HTTPS:** Web pages, e.g. `https://example.com`
- **Shortcuts:** Run Jarvis with `shortcuts://run-shortcut?name=Jarvis` <!-- full-width -->
- **App deep links:** Installed apps or specific content within them
  - **Spotify:** A track, e.g. `spotify:track:6rqhFgbbKwnb9MLmUQDhG6`
  - **Termius:** `termius://` to open the app
  - **Claude:** `claude://code` to open the Code tab
  - **ChatGPT:** `chatgpt://` to open the app <!-- Verify ChatGPT URL scheme on iOS before publishing -->

```rust
let notification = PushNotification::new("Homepage ready")
    .message("Your agent finished the redesign.")
    .redirection("https://github.com/acme/web/pull/482");

activitysmith.notifications.send(notification).await?;
```

### Actionable Push Notifications

![Actionable Push Notification with redirection and actions](https://cdn.activitysmith.com/features/actionable-push-notifications-2.png)

`open_url` actions open a web page, run an iOS Shortcut, or open an app when someone taps the button. Supported links:

- **HTTP/HTTPS:** Web pages, e.g. `https://example.com`
- **Shortcuts:** Run Jarvis with `shortcuts://run-shortcut?name=Jarvis` <!-- full-width -->
- **App deep links:** Installed apps or specific content within them
  - **Spotify:** A track, e.g. `spotify:track:6rqhFgbbKwnb9MLmUQDhG6`
  - **Termius:** `termius://` to open the app
  - **Claude:** `claude://code` to open the Code tab
  - **ChatGPT:** `chatgpt://` to open the app <!-- Verify ChatGPT URL scheme on iOS before publishing -->

Webhooks are executed by the ActivitySmith backend and must use HTTPS.

```rust
let notification = PushNotification::new("New subscription 💸")
    .message("Customer upgraded to Pro plan")
    .action(PushNotificationAction::open_url(
        "Open CRM",
        "https://crm.example.com/customers/cus_9f3a1d",
    ))
    .action(PushNotificationAction::open_url(
        "Chat with Jarvis",
        "shortcuts://run-shortcut?name=Jarvis",
    ))
    .action(
        PushNotificationAction::webhook(
            "Start Onboarding Workflow",
            "https://hooks.example.com/activitysmith/onboarding/start",
        )
        .method(WebhookMethod::Post)
        .body(json!({ "customer_id": "cus_9f3a1d", "plan": "pro" })),
    );

activitysmith.notifications.send(notification).await?;
```

### Interruption Levels

![Time Sensitive Push Notification](https://cdn.activitysmith.com/features/time-sensitive-push-notifications-v2.png)

Use `interruption_level` to choose how urgently iOS presents a Push Notification. Omit it for normal delivery. Explicit `InterruptionLevel::Active` has the same behavior as the default.

| Value | Behavior |
| --- | --- |
| `InterruptionLevel::Passive` | Appears quietly in the notification list, without sound or waking the screen. |
| `InterruptionLevel::Active` | Normal delivery, subject to the device's notification settings and Focus. This is the default. |
| `InterruptionLevel::TimeSensitive` | Can bypass Scheduled Summary and Focus when the user allows Time Sensitive Notifications for ActivitySmith. |

See Apple's [interruption levels](https://developer.apple.com/documentation/usernotifications/unnotificationinterruptionlevel) for the system behavior.

#### Passive

```rust
let notification = PushNotification::new("Daily summary")
    .message("All scheduled jobs completed successfully.")
    .interruption_level(InterruptionLevel::Passive);

activitysmith.notifications.send(notification).await?;
```

#### Active (default)

```rust
let notification = PushNotification::new("Deployment complete")
    .message("Your latest changes are live.")
    .interruption_level(InterruptionLevel::Active);

activitysmith.notifications.send(notification).await?;
```

Removing the interruption level from this example produces the same delivery behavior.

#### Time Sensitive

```rust
let notification = PushNotification::new("🚨 checkout-api is down")
    .message("500 errors on 62% of requests.")
    .interruption_level(InterruptionLevel::TimeSensitive);

activitysmith.notifications.send(notification).await?;
```

### Push Notification Sounds

Use `sound` to choose the sound a Push Notification plays. Omit it to play the Push Notifications sound picked in the ActivitySmith app under Settings > Sounds.

| Value | Behavior |
| --- | --- |
| `default` | Plays the sound picked on the device. This is the same as omitting `sound`. |
| `none` | Plays no sound. |
| A sound name | Plays one of the sounds bundled with the app: `arrive`, `bell`, `bells`, `bitflip`, `bloom`, `callout`, `chime`, `coin`, `corrupt`, `crest`, `cue`, `ding`, `drop`, `ember`, `emblem`, `flourish`, `glimmer`, `glint`, `glitch`, `lantern`, `nightfall`, `nudge`, `pixel`, `pop`, `signal`, `streak`, `tally`, `wand`, `whoosh`, or `zip`. |

Passive Push Notifications play no sound.

```rust
let notification = PushNotification::new("💸 New sale")
    .message("Pro plan, $29/month")
    .sound("coin");

activitysmith.notifications.send(notification).await?;
```

### Replace a Push Notification

Every send returns a `notification_id`. Pass it to `replace` to update a Push Notification you already sent, for example when an incident you alerted on is resolved. The replacement takes the old notification's place on the Lock Screen and in history instead of stacking a second one. It arrives silently, without sound or waking the screen, and goes to the same recipients as the original.

Omit `metadata` or `tags` to keep their stored values.

```rust
let alert = PushNotification::new("🚨 checkout-api is down")
    .message("500 errors on 62% of requests.");
let sent = activitysmith.notifications.send(alert).await?;

let recovered = PushNotificationReplacement::new(
    "✅ checkout-api recovered",
)
.message("Error rate is back to normal. Incident resolved.");
if let Some(id) = &sent.notification_id {
    activitysmith.notifications.replace(id, recovered).await?;
}
```

### Dismiss a Push Notification

Pass the `notification_id` to `dismiss` when a Push Notification no longer needs attention, for example after you answered an agent's question somewhere else.

Dismissing clears it from the Lock Screen and Notification Center on every device it was sent to. History keeps it.

Devices clear the notification in the background, so it can take a moment.

```rust
let question = PushNotification::new("🙋 Agent needs your input")
    .message("Approve the database migration?");
let sent = activitysmith.notifications.send(question).await?;

if let Some(id) = &sent.notification_id {
    activitysmith.notifications.dismiss(id).await?;
}
```

## Live Activities

Choose the Live Activity type that matches what you want to show:

![Value Live Activity showing revenue with a growth badge](https://cdn.activitysmith.com/features/value-live-activity.png)

**Value**: Show a single value on your Lock Screen, such as revenue, a queue count, or a temperature.

![Stats Live Activity with six labeled sales metrics](https://cdn.activitysmith.com/features/stats-live-activity.png)

**Stats**: Show up to 8 labeled values on your Lock Screen, from revenue and orders to uptime and conversion.

![Alert Live Activity showing a customer reactivation update](https://cdn.activitysmith.com/features/alert-live-activity.png)

**Alert**: Show status updates with a clear message, badge, and icon. When you add an action button, `color` controls the button tint.

![Metrics Live Activity with CPU and memory values](https://cdn.activitysmith.com/features/metrics-live-activity-start.png)

**Metrics**: Track two related values with segmented bars, such as CPU and memory.

![Segmented Progress Live Activity showing a workflow step](https://cdn.activitysmith.com/features/update-live-activity.png)

**Segmented Progress**: Show progress through a known set of steps, like build, test, deploy, and verify.

![Progress Live Activity showing percentage completion](https://cdn.activitysmith.com/features/progress-live-activity.png)

**Progress**: Show percentage progress for jobs that move continuously toward completion.

![Timer Live Activity showing a benchmark run countdown](https://cdn.activitysmith.com/features/timer-live-activity.png)

**Timer**: Count down from a duration, or count up from 00:00 while a job runs.

### Start & Update Live Activity

Use a stable stream key to identify the metric, job, deployment, or system you want to keep visible. The first `stream` call starts the Live Activity. Later calls with the same stream key update it.

> [!WARNING]
> iOS limits how often a Live Activity can update. Short bursts that end, like deployment steps, are fine. If one Live Activity keeps updating more often than every couple of minutes, iOS throttles it until the budget refills, roughly an hour, even though the API still returns `200`. [Learn more](https://activitysmith.com/docs/live-activities#update-frequency-and-ios-limits)

#### Value

![Value Live Activity example](https://cdn.activitysmith.com/features/value-live-activity.png)

```rust
let state = ContentState::value("Revenue", "$1,240")
    .color(Color::Green)
    .icon(Icon::new("dollarsign.circle").color(Color::Green))
    .badge(Badge::new("↑ 18%").color(Color::Purple));

activitysmith.live_activities.stream("revenue-today", state).await?;
```

Send a string or number in `value`. Strings keep their formatting, including currency symbols, units, and decimal places.

#### Stats

![Stats Live Activity example](https://cdn.activitysmith.com/features/stats-live-activity.png)

```rust
let state = ContentState::stats(
    "Sales",
    [
        ActivityMetric::new("Revenue", "$2430").color(Color::Blue),
        ActivityMetric::new("Orders", "37").color(Color::Green),
        ActivityMetric::new("Conversion", "4.8%").color(Color::Magenta),
        ActivityMetric::new("Avg Order", "$65.68").color(Color::Yellow),
        ActivityMetric::new("Refunds", "$84").color(Color::Red),
        ActivityMetric::new("New Buyers", "18").color(Color::Cyan),
    ],
)
.subtitle("last hour");

activitysmith.live_activities.stream("sales-hourly", state).await?;
```

#### Alert

![Alert Live Activity example](https://cdn.activitysmith.com/features/alert-live-activity.png)

```rust
let state = ContentState::alert(
    "Reactivation",
    "Lumen came back after 2 weeks",
)
.icon(Icon::new("cloud.sun").color(Color::Yellow))
.badge(Badge::new("Customer").color(Color::Magenta));

activitysmith.live_activities.stream("customer-ops", state).await?;
```

#### Metrics

![Metrics Live Activity example](https://cdn.activitysmith.com/features/metrics-live-activity-start.png)

```rust
let state = ContentState::metrics(
    "Server Health",
    [
        ActivityMetric::new("CPU", 9).unit("%"),
        ActivityMetric::new("MEM", 45).unit("%"),
    ],
)
.subtitle("prod-web-1");

activitysmith.live_activities.stream("prod-web-1", state).await?;
```

#### Segmented Progress

![Segmented Progress Live Activity example](https://cdn.activitysmith.com/features/update-live-activity.png)

```rust
// Step 2 of 3
let state = ContentState::segmented_progress("Nightly Backup", 2, 3)
    .subtitle("upload archive");

activitysmith.live_activities.stream("nightly-backup", state).await?;
```

#### Progress

![Progress Live Activity example](https://cdn.activitysmith.com/features/progress-live-activity.png)

```rust
let state = ContentState::progress("Search Reindex", 42)
    .subtitle("catalog-v2");

activitysmith.live_activities.stream("search-reindex", state).await?;
```

#### Timer

![Timer Live Activity example](https://cdn.activitysmith.com/features/timer-live-activity.png)

```rust
let state = ContentState::timer("Benchmark Run")
    .subtitle("sampling")
    .duration_seconds(300)
    .color(Color::Cyan);

activitysmith.live_activities.stream("benchmark-run", state).await?;
```

For a countdown, set `duration_seconds`. You can update the title, `subtitle`, `color`, or any other visible field as the work changes. Leave `duration_seconds` out unless you want to change the timer.

To start at 00:00 and count up, call `count_up` and leave out `duration_seconds`.

To count down to a set time, set `timer_end_at` instead of `duration_seconds`. If the timer started earlier, also set `timer_start_at`. The progress bar then shows the time already gone. Both accept any type that converts into `SystemTime`, such as the ones in `chrono`, `jiff`, and `time`.

```rust
use std::time::{Duration, SystemTime};

let started_at = SystemTime::now() - Duration::from_secs(10 * 60);

let state = ContentState::timer("Nightly Backup")
    .subtitle("uploading archive")
    .timer_start_at(started_at)
    .timer_end_at(started_at + Duration::from_secs(60 * 60));

activitysmith.live_activities.stream("nightly-backup", state).await?;
```

### End Live Activity

Call `end_stream` with the same stream key to end the Live Activity in its latest state. Call `end_stream_with` to show final values before it is removed. Set `auto_dismiss_seconds` or `auto_dismiss_minutes` to choose how long it stays visible. Seconds take precedence when you set both. Pass `0` to remove it immediately.

```rust
let state = ContentState::metrics(
    "Server Health",
    [
        ActivityMetric::new("CPU", 7).unit("%"),
        ActivityMetric::new("MEM", 38).unit("%"),
    ],
)
.subtitle("prod-web-1")
.auto_dismiss_seconds(30);

activitysmith
    .live_activities
    .end_stream_with("prod-web-1", state)
    .await?;
```

### Icons and Badges

Add more context to Live Activities with icons and badges.

#### Icon

Supported Live Activity types: `value`, `stats`, `alert`, `metrics`, `segmented_progress`, `progress`, and `timer`.

![Metrics Live Activity with an SF Symbol icon on the iPhone Lock Screen](https://cdn.activitysmith.com/features/metrics-live-activity-with-icon.png)

```rust
let state = ContentState::metrics(
    "Server Health",
    [
        ActivityMetric::new("CPU", 18).unit("%"),
        ActivityMetric::new("MEM", 42).unit("%"),
    ],
)
.subtitle("prod-web-1")
.icon(Icon::new("server.rack").color(Color::Blue));

activitysmith.live_activities.stream("prod-web-1", state).await?;
```

The `Icon` symbol is an Apple SF Symbol name. Browse the catalog with one of these tools:

- [ActivitySmith app](https://apps.apple.com/us/app/activitysmith/id6752254835) - Open Settings -> SF Symbols to browse 45 hand-picked icons ready to use
- [SF Symbols](https://developer.apple.com/sf-symbols/) - Apple's official macOS app
- [Interactful](https://apps.apple.com/app/interactful/id1528095640) - free third-party iOS app listing all SF Symbols under Foundations -> Iconography

#### Badge

Badges are supported by `value`, `alert`, `segmented_progress`, and `progress` Live Activities.

![Progress Live Activity with a badge on the iPhone Lock Screen](https://cdn.activitysmith.com/features/progress-live-activity-with-badge.png)

```rust
let state = ContentState::progress("Nightly Database Backup", 62)
    .subtitle("verify restore")
    .badge(Badge::new("S3").color(Color::Cyan));

activitysmith
    .live_activities
    .stream("nightly-database-backup", state)
    .await?;
```

### Colors

Choose from these colors for the Live Activity accent, including progress bars and action buttons, or apply them to an individual icon or badge:

`Color::Lime`, `Color::Green`, `Color::Cyan`, `Color::Blue`, `Color::Purple`, `Color::Magenta`, `Color::Red`, `Color::Orange`, `Color::Yellow`, `Color::Gray`

### Actions

![Metrics Live Activity with action](https://cdn.activitysmith.com/features/metrics-live-activity-action.png)

Live Activities can include an action button.

- `open_url`: Open a web page, run an iOS Shortcut, or open an app
- `webhook`: Trigger a backend GET/POST workflow

#### Open URL action

Open a web page, run an iOS Shortcut, or open an app when someone taps the button. Supported links:

- **HTTP/HTTPS:** Web pages, e.g. `https://example.com`
- **Shortcuts:** Run Jarvis with `shortcuts://run-shortcut?name=Jarvis` <!-- full-width -->
- **App deep links:** Installed apps or specific content within them
  - **Spotify:** A track, e.g. `spotify:track:6rqhFgbbKwnb9MLmUQDhG6`
  - **Termius:** `termius://` to open the app
  - **Claude:** `claude://code` to open the Code tab
  - **ChatGPT:** `chatgpt://` to open the app <!-- Verify ChatGPT URL scheme on iOS before publishing -->

```rust
let stream = LiveActivityStream::new(
    ContentState::metrics(
        "Server Health",
        [
            ActivityMetric::new("CPU", 76).unit("%"),
            ActivityMetric::new("MEM", 52).unit("%"),
        ],
    )
    .subtitle("prod-web-1"),
)
.action(LiveActivityAction::open_url(
    "Dashboard",
    "https://status.example.com/servers/prod-web-1",
));

activitysmith.live_activities.stream("prod-web-1", stream).await?;
```

#### Apple Shortcut action

```rust
let stream = LiveActivityStream::new(
    ContentState::metrics(
        "Server Health",
        [
            ActivityMetric::new("CPU", 76).unit("%"),
            ActivityMetric::new("MEM", 52).unit("%"),
        ],
    )
    .subtitle("prod-web-1"),
)
.action(LiveActivityAction::open_url(
    "Chat with Jarvis",
    "shortcuts://run-shortcut?name=Jarvis",
));

activitysmith.live_activities.stream("prod-web-1", stream).await?;
```

#### End after the tap

Call `dismiss_after_action` on an `open_url` button to end the Live Activity when someone taps it. The button opens its link, then the Live Activity ends.

```rust
let stream = LiveActivityStream::new(
    ContentState::alert(
        "Review Ready",
        "Claude finished the checkout refactor.",
    )
    .color(Color::Green),
)
.action(
    LiveActivityAction::open_url("Open Claude", "claude://code")
        .dismiss_after_action(),
);

activitysmith.live_activities.stream("agent-review", stream).await?;
```

#### Webhook action

```rust
let stream = LiveActivityStream::new(
    ContentState::segmented_progress("Reindexing product search", 7, 12)
        .subtitle("Shard 7 of 12"),
)
.action(
    LiveActivityAction::webhook(
        "Pause Reindex",
        "https://ops.example.com/hooks/search/reindex/pause",
    )
    .method(WebhookMethod::Post)
    .body(json!({
        "job_id": "reindex-2026-03-19",
        "requested_by": "activitysmith-rust",
    })),
);

activitysmith.live_activities.stream("search-reindex", stream).await?;
```

#### Secondary action

![Segmented Progress Live Activity with View Logs and Rollback buttons](https://cdn.activitysmith.com/features/live-activity-guide/secondary-action.png)

Use `secondary_action` when you want a second button beside the primary `action`.

The secondary action button is supported for `value`, `alert`, `segmented_progress`, and `progress` Live Activities. Both buttons use the same `open_url`, `webhook`, and Apple Shortcut payload shapes.

```rust
let stream = LiveActivityStream::new(
    ContentState::segmented_progress("Deploying payments-api", 3, 5)
        .subtitle("Running database migrations")
        .color(Color::Blue)
        .icon(Icon::new("shippingbox").color(Color::Purple))
        .badge(Badge::new("Prod").color(Color::Green)),
)
.action(LiveActivityAction::open_url(
    "View Logs",
    "https://ci.example.com/deploys/482",
))
.secondary_action(
    LiveActivityAction::webhook(
        "Rollback",
        "https://deploy.example.com/hooks/rollback",
    )
    .body(json!({
        "service": "payments-api",
        "deploy_id": "482",
    })),
);

activitysmith.live_activities.stream("deploy-payments-api", stream).await?;
```

### Live Activity Sounds

Starting a Live Activity plays the Live Activities sound picked in the ActivitySmith app. Updates and ends are silent. Set `sound` on a start, update, or end to choose its sound, with the same values as [Push Notification Sounds](#push-notification-sounds). A sound on an update or end plays only while the screen is on. Use it for moments that need attention, such as a failed step.

```rust
let stream = LiveActivityStream::new(
    ContentState::segmented_progress("Deploying API", 3, 4)
        .subtitle("Step 3 failed")
        .color(Color::Red),
)
.sound("glitch");

activitysmith.live_activities.stream("deploy-api", stream).await?;
```

### Live Activity Priority

When several Live Activities run at once, iOS shows one in the Dynamic Island and lists the rest on the Lock Screen. Set `relevance_score` when you start or update a Live Activity to choose the order. Send a number from 0 to 100. Higher numbers show first. Leave it out, and iOS picks the order. The score changes only the order. Every Live Activity is still delivered. A Live Activity keeps its score until you send a new one.

```rust
let stream = LiveActivityStream::new(
    ContentState::segmented_progress("Deploying API", 2, 4).subtitle("Step 2 of 4"),
)
.relevance_score(90);

activitysmith.live_activities.stream("deploy-api", stream).await?;
```

## Lock Screen Widgets

![Lock screen widgets](https://cdn.activitysmith.com/features/lock-screen-widgets.png)

ActivitySmith lets you display any value on your Lock Screen with widgets - SaaS metrics, revenue, signups, uptime, habits, or anything else you want to track. Send a value to a metric key, add a widget to your Lock Screen, and it fetches the latest value automatically.

Use the metric key to update its value. The first value creates the metric.

```rust
activitysmith.metrics.update("deploy.success_rate", 99.9).await?;
```

String metric values work too.

```rust
activitysmith.metrics.update("prod.status", "healthy").await?;
```

### Create a metric

Use `create` to set the label and how widgets show the value, such as currency, percent, or a unit. Omitted fields keep their current values, so you can call it every time your app starts.

```rust
let definition = MetricDefinition::new()
    .label("MRR")
    .format(MetricFormat::Currency)
    .currency_code("USD");

activitysmith.metrics.create("mrr", definition).await?;
activitysmith.metrics.update("mrr", 12450).await?;
```

You can also create and edit metrics in the [web app](https://activitysmith.com/app/widgets).

![Create widget metric](https://cdn.activitysmith.com/features/create-widget-metric-v2.png)

## App Icon Badge

![ActivitySmith app icon with an App Icon Badge](https://cdn.activitysmith.com/features/badge-count.png)

Show the number you care about on your ActivitySmith app icon. Track MRR, a customer count, a stock price, or any other value you want to keep in view.

App Icon Badge requires Push Notifications enabled. On your iPhone, open Settings > ActivitySmith > Notifications and turn on Allow Notifications.

### Set or update the badge value

```rust
activitysmith.badge_count(8333).await?;
```

### Clear the badge

Pass `0` to clear the badge.

```rust
activitysmith.badge_count(0).await?;
```

## Scheduling

Send a Push Notification or a Live Activity update later instead of right now. ActivitySmith stores the request and sends it at the time you pick, so your script can exit right after it schedules. See [Scheduling](https://activitysmith.com/docs/scheduling) for how scheduled sends work.

### Schedule a Push Notification

Call `schedule` with `send_in_seconds` to send it after a delay. `send` sends right away and refuses timing fields:

```rust
let reminder = PushNotification::new("Standup in 5 minutes").send_in_seconds(300);
let scheduled = activitysmith.notifications.schedule(reminder).await?;

println!("{}", scheduled.schedule_id);
```

Nothing is sent yet. The result is the scheduled send. Keep its `schedule_id` to check on it or cancel it.

To send at an exact time, call `send_at` instead with a `SystemTime`. Choose a time up to 30 days ahead. Set `send_at` or `send_in_seconds`, not both.

```rust
use std::time::{Duration, SystemTime};

let tomorrow = SystemTime::now() + Duration::from_secs(24 * 60 * 60);
let notice = PushNotification::new("Your trial ends tomorrow").send_at(tomorrow);
activitysmith.notifications.schedule(notice).await?;
```

### Schedule Live Activity Updates

`schedule_stream` and `schedule_end_stream` take a `LiveActivityStream` and a `LiveActivityStreamEnd`. This starts a 15-minute timer in one minute and ends it 16 minutes from now:

```rust
let timer = ContentState::timer("Standup").duration_seconds(900);
let start = LiveActivityStream::new(timer).send_in_seconds(60);
activitysmith
    .live_activities
    .schedule_stream("standup-timer", start)
    .await?;

let end = LiveActivityStreamEnd::new().send_in_seconds(960);
activitysmith
    .live_activities
    .schedule_end_stream("standup-timer", end)
    .await?;
```

Updates to the same stream go out in order of their send times.

### List and Cancel Scheduled Sends

List what is still waiting:

```rust
let options = ScheduledSendListOptions::new().status(ScheduledSendStatus::Scheduled);
let list = activitysmith.scheduled.list(options).await?;
for send in list.scheduled {
    println!("{} {} {}", send.schedule_id, send.kind, send.send_at);
}
```

Cancel a scheduled send before it goes out:

```rust
activitysmith
    .scheduled
    .cancel("sch_4f2a9c1e7b3d5a8e6c0f1b2d")
    .await?;
```

After it goes out, `get` shows the result, such as the `notification_id` it created:

```rust
let send = activitysmith
    .scheduled
    .get("sch_4f2a9c1e7b3d5a8e6c0f1b2d")
    .await?;
println!("{} {:?}", send.status, send.result);
```

## Metadata

Metadata adds extra information to Push Notification and Live Activity details in ActivitySmith. It does not appear in the notification or Live Activity on your device.

```rust
let notification = PushNotification::new("New subscription 💸")
    .message("Customer upgraded to Pro plan")
    .metadata("customer_id", "382")
    .metadata("plan", "Pro")
    .metadata("amount", 29)
    .metadata("trial", false);

activitysmith.notifications.send(notification).await?;

let stream = LiveActivityStream::new(
    ContentState::progress("Customer Import", 60),
)
.metadata("job_id", "import-382")
.metadata("records", 1200);

activitysmith
    .live_activities
    .stream("customer-import", stream)
    .await?;
```

Values can be strings, numbers, or booleans. Metadata supports up to 50 entries and 16 KB of JSON, with keys up to 100 characters and strings up to 4,000 characters. Nested objects, arrays, and null values are not supported.

## Tags

Use Tags to organize and filter Push Notification and Live Activity history. Tags are created automatically when you first use them.

```rust
let notification = PushNotification::new("New subscription 💸")
    .message("Customer upgraded to Pro plan")
    .tags(["user:382", "billing"]);

activitysmith.notifications.send(notification).await?;
```

On Live Activity updates and ends, leave out `tags` to keep existing Tags, call `tags` to replace them, or call `clear_tags` to remove them. `clear_metadata` does the same for Metadata.

```rust
let state = ContentState::progress("Customer Import", 60);
let update = LiveActivityUpdate::new("YOUR_ACTIVITY_ID", state)
    .clear_tags();

activitysmith.live_activities.update(update).await?;
```

## Channels

Use `channels` to target specific team members or devices when sending Push Notifications, Live Activities, or App Icon Badge updates. Omit it for account-wide delivery.

```rust
let notification = PushNotification::new("New subscription 💸")
    .message("Customer upgraded to Pro plan")
    .channels(["sales", "customer-success"]);

activitysmith.notifications.send(notification).await?;

let stream = LiveActivityStream::new(
    ContentState::segmented_progress("Nightly database backup", 1, 3),
)
.channels(["ios-builds"]);

activitysmith.live_activities.stream("nightly-backup", stream).await?;

activitysmith
    .badge_count_for_channels(3, ["sales", "customer-success"])
    .await?;
```

To send a Push Notification only to named [team members](https://activitysmith.com/docs/team#send-to-one-team-member), use `users` with the email each one signs in with. It works for Push Notifications only. Do not combine it with `channels`.

```rust
let notification = PushNotification::new("Northwind is yours")
    .message("Wants a demo for 25 people.")
    .users(["maria@example.com"]);

activitysmith.notifications.send(notification).await?;
```

## Paired Devices

List the iPhones and iPads paired to your account, for example to check that a device is paired before you send. Active devices come first:

```rust
let options = DeviceListOptions::new();
let list = activitysmith.devices.list(options).await?;

for device in list.devices {
    println!(
        "{:?} {:?} {}",
        device.device_name, device.system_name, device.is_active
    );
}
```

An empty list means no device is paired. Install ActivitySmith on your iPhone, sign in with the same account, and allow notifications. Channel-scoped API keys cannot list devices.

Call `include_inactive` to also list devices that can no longer receive deliveries:

```rust
let options = DeviceListOptions::new().include_inactive();
let list = activitysmith.devices.list(options).await?;
```

## Error Handling

Every call returns a `Result`. Match on `Error::Api` to read the API's answer:

```rust
let notification = PushNotification::new("Deployment complete");

match activitysmith.notifications.send(notification).await {
    Ok(sent) => println!("Sent {:?}", sent.notification_id),
    Err(Error::Api(error)) if error.is_rate_limited() => {
        println!("Try again later: {}", error.message);
    }
    Err(Error::Api(error)) => {
        println!("{} {}", error.status, error.message);
    }
    Err(error) => return Err(error.into()),
}
```

## Additional Resources

### [Crates.io Package](https://crates.io/crates/activitysmith)

Install the ActivitySmith Rust SDK from crates.io

### [Laravel Rust SDK](https://activitysmith.com/docs/sdks/laravel-rust)

Send Push Notifications and Live Activities from Laravel notifications
