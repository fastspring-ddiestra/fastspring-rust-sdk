pub use crate::prelude::*;

/// Pricing details for the next billing period.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod {
    /// The price amount for the next period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// The period details for the price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod {
    pub fn builder() -> UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodBuilder
    {
        <UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodBuilder {
    amount: Option<f64>,
    period: Option<UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn period(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod,
    ) -> Self {
        self.period = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod, BuildError>
    {
        Ok(
            UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod {
                amount: self.amount,
                period: self.period,
            },
        )
    }
}
