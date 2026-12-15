pub use crate::prelude::*;

/// The period details for the price.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod {
    /// The number of periods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The unit of time for the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod {
    pub fn builder(
    ) -> UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriodBuilder {
        <UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriodBuilder {
    count: Option<i64>,
    unit: Option<String>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriodBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod`].
    pub fn build(
        self,
    ) -> Result<
        UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod,
        BuildError,
    > {
        Ok(
            UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriodPeriod {
                count: self.count,
                unit: self.unit,
            },
        )
    }
}
