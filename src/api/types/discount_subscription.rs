pub use crate::prelude::*;

/// Discount applied to the subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountSubscription {
    /// Type of discount (amount or percent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<DiscountSubscriptionType>,
    /// Fixed discount amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// Percentage discount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub percentage: Option<f64>,
    /// Duration of the discount (number of billing periods or "all" for indefinite).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

impl DiscountSubscription {
    pub fn builder() -> DiscountSubscriptionBuilder {
        <DiscountSubscriptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountSubscriptionBuilder {
    r#type: Option<DiscountSubscriptionType>,
    amount: Option<f64>,
    percentage: Option<f64>,
    duration: Option<String>,
}

impl DiscountSubscriptionBuilder {
    pub fn r#type(mut self, value: DiscountSubscriptionType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn percentage(mut self, value: f64) -> Self {
        self.percentage = Some(value);
        self
    }

    pub fn duration(mut self, value: impl Into<String>) -> Self {
        self.duration = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DiscountSubscription`].
    pub fn build(self) -> Result<DiscountSubscription, BuildError> {
        Ok(DiscountSubscription {
            r#type: self.r#type,
            amount: self.amount,
            percentage: self.percentage,
            duration: self.duration,
        })
    }
}
