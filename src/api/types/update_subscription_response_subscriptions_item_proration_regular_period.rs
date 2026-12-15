pub use crate::prelude::*;

/// Details about the regular billing period.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod {
    /// Time unit for the billing period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Number of units in the billing period.
    #[serde(rename = "unitCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_count: Option<i64>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod {
    pub fn builder() -> UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriodBuilder {
        <UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriodBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriodBuilder {
    unit: Option<String>,
    unit_count: Option<i64>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriodBuilder {
    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    pub fn unit_count(mut self, value: i64) -> Self {
        self.unit_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod`].
    pub fn build(
        self,
    ) -> Result<UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod, BuildError> {
        Ok(
            UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod {
                unit: self.unit,
                unit_count: self.unit_count,
            },
        )
    }
}
