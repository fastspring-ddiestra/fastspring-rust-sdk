pub use crate::prelude::*;

/// Response returned upon successful creation of a group.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermCreateResponse {
    /// The action performed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Account ID associated with the group.
    #[serde(rename = "accountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    #[serde(rename = "coTermGroup")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_group: Option<CoTermGroupObject>,
}

impl CoTermCreateResponse {
    pub fn builder() -> CoTermCreateResponseBuilder {
        <CoTermCreateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermCreateResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    account_id: Option<String>,
    co_term_group: Option<CoTermGroupObject>,
}

impl CoTermCreateResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn co_term_group(mut self, value: CoTermGroupObject) -> Self {
        self.co_term_group = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermCreateResponse`].
    pub fn build(self) -> Result<CoTermCreateResponse, BuildError> {
        Ok(CoTermCreateResponse {
            action: self.action,
            result: self.result,
            account_id: self.account_id,
            co_term_group: self.co_term_group,
        })
    }
}
