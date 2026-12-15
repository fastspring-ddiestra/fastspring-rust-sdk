pub use crate::prelude::*;

/// Response returned after updating a group (Add/Remove).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CoTermUpdateResponse {
    /// The action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Results of the add/remove operation. Contains status or full preview details.
    #[serde(rename = "coTermChangesResult")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_changes_result: Option<Vec<SubscriptionChangeResult>>,
}

impl CoTermUpdateResponse {
    pub fn builder() -> CoTermUpdateResponseBuilder {
        <CoTermUpdateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermUpdateResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    co_term_changes_result: Option<Vec<SubscriptionChangeResult>>,
}

impl CoTermUpdateResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn co_term_changes_result(mut self, value: Vec<SubscriptionChangeResult>) -> Self {
        self.co_term_changes_result = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermUpdateResponse`].
    pub fn build(self) -> Result<CoTermUpdateResponse, BuildError> {
        Ok(CoTermUpdateResponse {
            action: self.action,
            result: self.result,
            co_term_changes_result: self.co_term_changes_result,
        })
    }
}
