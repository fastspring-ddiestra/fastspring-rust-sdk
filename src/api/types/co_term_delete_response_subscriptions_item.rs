pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermDeleteResponseSubscriptionsItem {
    /// The ID of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The new status of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl CoTermDeleteResponseSubscriptionsItem {
    pub fn builder() -> CoTermDeleteResponseSubscriptionsItemBuilder {
        <CoTermDeleteResponseSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermDeleteResponseSubscriptionsItemBuilder {
    subscription: Option<String>,
    status: Option<String>,
}

impl CoTermDeleteResponseSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CoTermDeleteResponseSubscriptionsItem`].
    pub fn build(self) -> Result<CoTermDeleteResponseSubscriptionsItem, BuildError> {
        Ok(CoTermDeleteResponseSubscriptionsItem {
            subscription: self.subscription,
            status: self.status,
        })
    }
}
