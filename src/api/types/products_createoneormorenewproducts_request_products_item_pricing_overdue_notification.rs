pub use crate::prelude::*;

/// Overdue notification settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification {
    /// Whether overdue notifications are enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Interval for overdue notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval:
        Option<CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationInterval>,
    /// Length of the overdue notification interval (e.g., 1 week).
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Total number of times an overdue notification will be sent over the interval length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification {
    pub fn builder(
    ) -> CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationBuilder {
    enabled: Option<bool>,
    interval:
        Option<CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationInterval>,
    interval_length: Option<i64>,
    amount: Option<i64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn interval(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingOverdueNotificationInterval,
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

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification, BuildError>
    {
        Ok(
            CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification {
                enabled: self.enabled,
                interval: self.interval,
                interval_length: self.interval_length,
                amount: self.amount,
            },
        )
    }
}
