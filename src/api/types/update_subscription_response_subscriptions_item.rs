pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionResponseSubscriptionsItem {
    /// The unique identifier of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The action performed on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Indicates whether proration was applied to the subscription update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated: Option<bool>,
    /// Details of proration calculations, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration: Option<UpdateSubscriptionResponseSubscriptionsItemProration>,
}

impl UpdateSubscriptionResponseSubscriptionsItem {
    pub fn builder() -> UpdateSubscriptionResponseSubscriptionsItemBuilder {
        <UpdateSubscriptionResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemBuilder {
    subscription: Option<String>,
    action: Option<String>,
    result: Option<String>,
    prorated: Option<bool>,
    proration: Option<UpdateSubscriptionResponseSubscriptionsItemProration>,
}

impl UpdateSubscriptionResponseSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn prorated(mut self, value: bool) -> Self {
        self.prorated = Some(value);
        self
    }

    pub fn proration(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProration,
    ) -> Self {
        self.proration = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItem`].
    pub fn build(self) -> Result<UpdateSubscriptionResponseSubscriptionsItem, BuildError> {
        Ok(UpdateSubscriptionResponseSubscriptionsItem {
            subscription: self.subscription,
            action: self.action,
            result: self.result,
            prorated: self.prorated,
            proration: self.proration,
        })
    }
}
