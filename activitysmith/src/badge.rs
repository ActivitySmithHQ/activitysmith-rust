use serde::{Deserialize, Serialize};

use crate::Target;

#[derive(Serialize)]
pub(crate) struct BadgeCountRequest {
    pub(crate) badge: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) target: Option<Target>,
}

/// The response to an App Icon Badge update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BadgeCountResponse {
    /// Whether the badge was updated.
    pub success: bool,
    /// The count that was set.
    pub badge: u32,
    /// Devices that accepted the new count.
    pub devices_updated: u64,
    /// Account members with an updated device.
    pub users_updated: u64,
    /// The Channels that received the count, or `None` for the whole account.
    pub effective_channel_slugs: Option<Vec<String>>,
    /// When ActivitySmith handled the request, in RFC 3339.
    pub timestamp: String,
    /// Devices the request was meant for.
    pub devices_targeted: Option<u64>,
    /// Devices turned off because they can no longer receive the badge.
    pub devices_deactivated: Option<u64>,
    /// Devices that Apple reported as unregistered.
    pub devices_unregistered: Option<u64>,
}
