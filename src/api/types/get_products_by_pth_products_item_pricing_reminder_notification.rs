pub use crate::prelude::*;

/// Reminder notification settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemPricingReminderNotification {
    /// Whether reminder notifications are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Interval for reminder notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<GetProductsByPthProductsItemPricingReminderNotificationInterval>,
    /// Length of the reminder interval (e.g., 1 week).
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
}

impl GetProductsByPthProductsItemPricingReminderNotification {
    pub fn builder() -> GetProductsByPthProductsItemPricingReminderNotificationBuilder {
        <GetProductsByPthProductsItemPricingReminderNotificationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingReminderNotificationBuilder {
    enabled: Option<bool>,
    interval: Option<GetProductsByPthProductsItemPricingReminderNotificationInterval>,
    interval_length: Option<i64>,
}

impl GetProductsByPthProductsItemPricingReminderNotificationBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn interval(
        mut self,
        value: GetProductsByPthProductsItemPricingReminderNotificationInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingReminderNotification`].
    pub fn build(
        self,
    ) -> Result<GetProductsByPthProductsItemPricingReminderNotification, BuildError> {
        Ok(GetProductsByPthProductsItemPricingReminderNotification {
            enabled: self.enabled,
            interval: self.interval,
            interval_length: self.interval_length,
        })
    }
}
