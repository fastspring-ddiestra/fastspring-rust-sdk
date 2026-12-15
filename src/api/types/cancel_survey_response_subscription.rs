pub use crate::prelude::*;

/// Subscription and product metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelSurveyResponseSubscription {
    /// Unique identifier of the subscription.
    #[serde(rename = "subscriptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<CancelSurveyResponseSubscriptionProduct>,
}

impl CancelSurveyResponseSubscription {
    pub fn builder() -> CancelSurveyResponseSubscriptionBuilder {
        <CancelSurveyResponseSubscriptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelSurveyResponseSubscriptionBuilder {
    subscription_id: Option<String>,
    product: Option<CancelSurveyResponseSubscriptionProduct>,
}

impl CancelSurveyResponseSubscriptionBuilder {
    pub fn subscription_id(mut self, value: impl Into<String>) -> Self {
        self.subscription_id = Some(value.into());
        self
    }

    pub fn product(mut self, value: CancelSurveyResponseSubscriptionProduct) -> Self {
        self.product = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CancelSurveyResponseSubscription`].
    pub fn build(self) -> Result<CancelSurveyResponseSubscription, BuildError> {
        Ok(CancelSurveyResponseSubscription {
            subscription_id: self.subscription_id,
            product: self.product,
        })
    }
}
