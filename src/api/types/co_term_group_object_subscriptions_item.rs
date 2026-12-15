pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermGroupObjectSubscriptionsItem {
    /// The subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The status of the subscription within the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl CoTermGroupObjectSubscriptionsItem {
    pub fn builder() -> CoTermGroupObjectSubscriptionsItemBuilder {
        <CoTermGroupObjectSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermGroupObjectSubscriptionsItemBuilder {
    subscription: Option<String>,
    status: Option<String>,
}

impl CoTermGroupObjectSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CoTermGroupObjectSubscriptionsItem`].
    pub fn build(self) -> Result<CoTermGroupObjectSubscriptionsItem, BuildError> {
        Ok(CoTermGroupObjectSubscriptionsItem {
            subscription: self.subscription,
            status: self.status,
        })
    }
}
