pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOneAccountResponse {
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl CreateOneAccountResponse {
    pub fn builder() -> CreateOneAccountResponseBuilder {
        <CreateOneAccountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOneAccountResponseBuilder {
    account: Option<String>,
    id: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl CreateOneAccountResponseBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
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

    /// Consumes the builder and constructs a [`CreateOneAccountResponse`].
    pub fn build(self) -> Result<CreateOneAccountResponse, BuildError> {
        Ok(CreateOneAccountResponse {
            account: self.account,
            id: self.id,
            action: self.action,
            result: self.result,
        })
    }
}
