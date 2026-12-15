pub use crate::prelude::*;

/// Pricing details for the previous billing period.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod {
    /// The price amount for the previous period.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// The period details for the price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodPeriod>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod {
    pub fn builder(
    ) -> UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodBuilder {
        <UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodBuilder {
    amount: Option<f64>,
    period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodPeriod>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn period(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriodPeriod,
    ) -> Self {
        self.period = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod`].
    pub fn build(
        self,
    ) -> Result<
        UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod,
        BuildError,
    > {
        Ok(
            UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod {
                amount: self.amount,
                period: self.period,
            },
        )
    }
}
