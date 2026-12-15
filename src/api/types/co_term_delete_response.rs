pub use crate::prelude::*;

/// Response returned after deleting a co-term group.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermDeleteResponse {
    /// The action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// List of subscriptions that were ungrouped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<CoTermDeleteResponseSubscriptionsItem>>,
}

impl CoTermDeleteResponse {
    pub fn builder() -> CoTermDeleteResponseBuilder {
        <CoTermDeleteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermDeleteResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    subscriptions: Option<Vec<CoTermDeleteResponseSubscriptionsItem>>,
}

impl CoTermDeleteResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn subscriptions(mut self, value: Vec<CoTermDeleteResponseSubscriptionsItem>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermDeleteResponse`].
    pub fn build(self) -> Result<CoTermDeleteResponse, BuildError> {
        Ok(CoTermDeleteResponse {
            action: self.action,
            result: self.result,
            subscriptions: self.subscriptions,
        })
    }
}
