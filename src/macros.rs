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

pub(crate) use {channel_setter, history_setters, text_setters};
