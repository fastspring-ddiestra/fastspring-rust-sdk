pub use crate::prelude::*;

/// Overdue notification settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemPricingOverdueNotification {
    /// Whether overdue notifications are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Interval for overdue notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<GetProductsByPthProductsItemPricingOverdueNotificationInterval>,
    /// Length of the overdue notification interval (e.g., 1 week).
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Total number of times an overdue notification will be sent over the interval length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
}

impl GetProductsByPthProductsItemPricingOverdueNotification {
    pub fn builder() -> GetProductsByPthProductsItemPricingOverdueNotificationBuilder {
        <GetProductsByPthProductsItemPricingOverdueNotificationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingOverdueNotificationBuilder {
    enabled: Option<bool>,
    interval: Option<GetProductsByPthProductsItemPricingOverdueNotificationInterval>,
    interval_length: Option<i64>,
    amount: Option<i64>,
}

impl GetProductsByPthProductsItemPricingOverdueNotificationBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn interval(
        mut self,
        value: GetProductsByPthProductsItemPricingOverdueNotificationInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricingOverdueNotification`].
    pub fn build(
        self,
    ) -> Result<GetProductsByPthProductsItemPricingOverdueNotification, BuildError> {
        Ok(GetProductsByPthProductsItemPricingOverdueNotification {
            enabled: self.enabled,
            interval: self.interval,
            interval_length: self.interval_length,
            amount: self.amount,
        })
    }
}
