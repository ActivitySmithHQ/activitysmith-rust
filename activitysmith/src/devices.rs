use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::client::{Api, NO_BODY};
use crate::transport::Method;

/// Lists paired iPhones and iPads. Reach it through
/// [`ActivitySmith::devices`](crate::ActivitySmith::devices).
#[derive(Debug, Clone)]
pub struct Devices {
    api: Api,
}

impl Devices {
    pub(crate) fn new(api: Api) -> Self {
        Self { api }
    }

    /// List the iPhones and iPads paired to the account, active devices first.
    ///
    /// Channel-scoped API keys can't list devices.
    ///
    /// # Errors
    ///
    /// Fails when the request fails or ActivitySmith refuses it.
    pub async fn list(&self, options: DeviceListOptions) -> Result<DeviceList> {
        let mut query = Vec::new();
        if let Some(limit) = options.limit {
            query.push(format!("limit={limit}"));
        }
        if let Some(offset) = options.offset {
            query.push(format!("offset={offset}"));
        }
        if options.include_inactive {
            query.push("include_inactive=true".to_owned());
        }
        let path = if query.is_empty() {
            "/account/devices".to_owned()
        } else {
            format!("/account/devices?{}", query.join("&"))
        };

        self.api.send(Method::Get, &path, NO_BODY).await
    }
}

/// Which devices to list. The default lists up to 100 active devices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeviceListOptions {
    /// The most devices to return, from 1 to 100.
    pub limit: Option<u32>,
    /// Devices to skip, for paging.
    pub offset: Option<u32>,
    /// Whether to include devices that can no longer receive deliveries.
    pub include_inactive: bool,
}

impl DeviceListOptions {
    /// Up to 100 active devices.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return at most this many devices, from 1 to 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Skip this many devices. Pass
    /// [`next_offset`](DeviceListMeta::next_offset) to read the next page.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Also list devices that can no longer receive Push Notifications or Live Activities.
    #[must_use]
    pub fn include_inactive(mut self) -> Self {
        self.include_inactive = true;
        self
    }
}

/// One page of paired devices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeviceList {
    /// The devices. Empty when no device is paired.
    pub devices: Vec<Device>,
    /// Where this page is in the whole list.
    pub meta: DeviceListMeta,
}

/// Where a page is in the whole list of devices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DeviceListMeta {
    /// Devices that match the options.
    pub total: u32,
    /// The most devices in this page.
    pub limit: u32,
    /// Devices skipped before this page.
    pub offset: u32,
    /// Whether there is another page.
    pub has_more: bool,
    /// The offset of the next page, or `None` on the last one.
    pub next_offset: Option<u32>,
    /// Whether the list includes inactive devices.
    pub include_inactive: bool,
}

/// An iPhone or iPad paired to the account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Device {
    /// The email of the account member who paired the device.
    pub user_email: String,
    /// The device ID. Use it to assign the device to Channels.
    pub device_id: String,
    /// The platform, such as `ios`. iPhones and iPads both report `ios`.
    pub device_type: Option<String>,
    /// Whether the device can receive Push Notifications or Live Activities.
    pub is_active: bool,
    /// Whether each delivery token is active, by token type.
    pub token_status: BTreeMap<String, bool>,
    /// The ActivitySmith app version on the device.
    pub app_version: Option<String>,
    /// The name set on the device.
    pub device_name: Option<String>,
    /// The operating system, such as `iOS` or `iPadOS`.
    pub system_name: Option<String>,
    /// The operating system version.
    pub system_version: Option<String>,
    /// When the device was first paired, in RFC 3339.
    pub created_at: Option<String>,
    /// When the device last updated its pairing, in RFC 3339.
    pub updated_at: Option<String>,
}
