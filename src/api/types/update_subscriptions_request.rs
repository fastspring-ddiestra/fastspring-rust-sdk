pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequest {
    /// List of subscription changes to apply.
    #[serde(default)]
    pub subscriptions: Vec<UpdateSubscriptionsRequestSubscriptionsItem>,
}

impl UpdateSubscriptionsRequest {
    pub fn builder() -> UpdateSubscriptionsRequestBuilder {
        <UpdateSubscriptionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestBuilder {
    subscriptions: Option<Vec<UpdateSubscriptionsRequestSubscriptionsItem>>,
}

impl UpdateSubscriptionsRequestBuilder {
    pub fn subscriptions(
        mut self,
        value: Vec<UpdateSubscriptionsRequestSubscriptionsItem>,
    ) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscriptions`](UpdateSubscriptionsRequestBuilder::subscriptions)
    pub fn build(self) -> Result<UpdateSubscriptionsRequest, BuildError> {
        Ok(UpdateSubscriptionsRequest {
            subscriptions: self
                .subscriptions
                .ok_or_else(|| BuildError::missing_field("subscriptions"))?,
        })
    }
}
