pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveUpdateAccountResponse {
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl RetrieveUpdateAccountResponse {
    pub fn builder() -> RetrieveUpdateAccountResponseBuilder {
        <RetrieveUpdateAccountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveUpdateAccountResponseBuilder {
    id: Option<String>,
    account: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl RetrieveUpdateAccountResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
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

    /// Consumes the builder and constructs a [`RetrieveUpdateAccountResponse`].
    pub fn build(self) -> Result<RetrieveUpdateAccountResponse, BuildError> {
        Ok(RetrieveUpdateAccountResponse {
            id: self.id,
            account: self.account,
            action: self.action,
            result: self.result,
        })
    }
}
