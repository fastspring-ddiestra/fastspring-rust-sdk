pub use crate::prelude::*;

/// The criteria used to group subscriptions (currency, interval, etc).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GroupingCriteria {
    /// Allowed billing intervals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<Vec<GroupingCriteriaIntervalItem>>,
    /// Allowed currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<Vec<String>>,
    /// Allowed payment methods.
    #[serde(rename = "paymentMethods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_methods: Option<Vec<GroupingCriteriaPaymentMethodsItem>>,
}

impl GroupingCriteria {
    pub fn builder() -> GroupingCriteriaBuilder {
        <GroupingCriteriaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GroupingCriteriaBuilder {
    interval: Option<Vec<GroupingCriteriaIntervalItem>>,
    currency: Option<Vec<String>>,
    payment_methods: Option<Vec<GroupingCriteriaPaymentMethodsItem>>,
}

impl GroupingCriteriaBuilder {
    pub fn interval(mut self, value: Vec<GroupingCriteriaIntervalItem>) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn currency(mut self, value: Vec<String>) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn payment_methods(mut self, value: Vec<GroupingCriteriaPaymentMethodsItem>) -> Self {
        self.payment_methods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GroupingCriteria`].
    pub fn build(self) -> Result<GroupingCriteria, BuildError> {
        Ok(GroupingCriteria {
            interval: self.interval,
            currency: self.currency,
            payment_methods: self.payment_methods,
        })
    }
}
