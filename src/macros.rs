/// Adds builder methods that set an optional text field.
macro_rules! text_setters {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $(
            $(#[$doc])*
            #[must_use]
            pub fn $name(mut self, $name: impl Into<String>) -> Self {
                self.$name = Some($name.into());
                self
            }
        )*
    };
}

/// Adds the Metadata and Tags builder methods.
macro_rules! history_setters {
    () => {
        /// Add one entry of Metadata, which appears in the details in ActivitySmith but not on
        /// the device. Call it again for more entries, up to 50.
        #[must_use]
        pub fn metadata(
            mut self,
            key: impl Into<String>,
            value: impl Into<$crate::MetadataValue>,
        ) -> Self {
            self.metadata
                .get_or_insert_default()
                .insert(key.into(), value.into());
            self
        }

        /// Set the Tags that organize and filter history. Replaces any Tags set before.
        #[must_use]
        pub fn tags<T: Into<String>>(mut self, tags: impl IntoIterator<Item = T>) -> Self {
            self.tags = Some(tags.into_iter().map(Into::into).collect());
            self
        }
    };
    (clearable) => {
        $crate::macros::history_setters!();

        /// Remove the stored Metadata. Without this call or new entries, it stays as it is.
        #[must_use]
        pub fn clear_metadata(mut self) -> Self {
            self.metadata = Some($crate::Metadata::new());
            self
        }

        /// Remove the stored Tags. Without this call or new Tags, they stay as they are.
        #[must_use]
        pub fn clear_tags(mut self) -> Self {
            self.tags = Some(Vec::new());
            self
        }
    };
}

/// Adds the builder method that targets Channels.
macro_rules! channel_setter {
    () => {
        /// Send only to these Channels. Without it, the whole account receives the request.
        ///
        /// ActivitySmith refuses an empty list instead of sending to everyone.
        #[must_use]
        pub fn channels<T: Into<String>>(mut self, channels: impl IntoIterator<Item = T>) -> Self {
            self.target = Some($crate::Target::channels(channels));
            self
        }
    };
}

/// Adds the builder methods that schedule a request for later. `$what` says what happens, such as
/// "Send the Push Notification", and `$schedule` links the method that schedules it.
macro_rules! schedule_setters {
    ($what:literal, $schedule:literal) => {
        #[doc = concat!($what, " at this time instead of now, up to 30 days ahead.")]
        #[doc = ""]
        #[doc = concat!("Then call ", $schedule, " instead.")]
        #[doc = "Set this or [`send_in_seconds`](Self::send_in_seconds), not both. Accepts any type"]
        #[doc = "that converts into [`SystemTime`](std::time::SystemTime), such as the ones in"]
        #[doc = "`chrono`, `jiff`, and `time`."]
        #[must_use]
        pub fn send_at(mut self, time: impl Into<std::time::SystemTime>) -> Self {
            self.send_at = Some($crate::time::rfc3339(time.into()));
            self
        }

        #[doc = concat!($what, " after this many seconds instead of now, up to 30 days (2,592,000")]
        #[doc = "seconds). The wait starts when ActivitySmith gets the request, so your own clock"]
        #[doc = "does not matter."]
        #[doc = ""]
        #[doc = concat!("Then call ", $schedule, " instead.")]
        #[doc = "Set this or [`send_at`](Self::send_at), not both."]
        #[must_use]
        pub fn send_in_seconds(mut self, seconds: u32) -> Self {
            self.send_in_seconds = Some(seconds);
            self
        }
    };
}

pub(crate) use {channel_setter, history_setters, schedule_setters, text_setters};
