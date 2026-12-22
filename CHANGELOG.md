## 1.2.0

Adds team member targeting. Call `.users([...])` with team member emails on a `PushNotification` to send it only to their devices, with `send` or `schedule`. It works only for Push Notifications. `.users()` and `.channels()` set the same target, so the last call wins.

## 1.1.0

Adds scheduling. Set `.send_at()` or `.send_in_seconds()` and call `schedule`, `schedule_stream`, or `schedule_end_stream` to send it later, up to 30 days ahead. Use `scheduled.list`, `scheduled.get`, and `scheduled.cancel` to check on a scheduled send or cancel it before it goes out.

## 1.0.0

Adds `relevance_score` to Live Activity start, update, and stream requests, so the Live Activity with the highest score shows first in the Dynamic Island and on the Lock Screen.

## 0.1.0

The first release of the Rust SDK. Send, replace, and dismiss Push Notifications. Start, update, and end Live Activities of every type. Create and update Lock Screen Widget metrics, set the App Icon Badge, and list paired devices.
