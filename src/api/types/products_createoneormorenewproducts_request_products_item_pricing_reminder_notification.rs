pub use crate::prelude::*;

/// Reminder notification settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingReminderNotification {
    /// Whether reminder notifications are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Interval for reminder notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval:
        Option<CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationInterval>,
    /// Length of the reminder interval (e.g., 1 week).
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingReminderNotification {
    pub fn builder(
    ) -> CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationBuilder {
    enabled: Option<bool>,
    interval:
        Option<CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationInterval>,
    interval_length: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn interval(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingReminderNotificationInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingReminderNotification`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingReminderNotification, BuildError>
    {
        Ok(
            CreateoneormorenewproductsRequestProductsItemPricingReminderNotification {
                enabled: self.enabled,
                interval: self.interval,
                interval_length: self.interval_length,
            },
        )
    }
}
