pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOneAccountResponse {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<RetrieveUpdateAccountResponse>>,
}

impl UpdateOneAccountResponse {
    pub fn builder() -> UpdateOneAccountResponseBuilder {
        <UpdateOneAccountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOneAccountResponseBuilder {
    id: Option<String>,
    account: Option<String>,
    action: Option<String>,
    result: Option<String>,
    accounts: Option<Vec<RetrieveUpdateAccountResponse>>,
}

impl UpdateOneAccountResponseBuilder {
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

    pub fn accounts(mut self, value: Vec<RetrieveUpdateAccountResponse>) -> Self {
        self.accounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOneAccountResponse`].
    pub fn build(self) -> Result<UpdateOneAccountResponse, BuildError> {
        Ok(UpdateOneAccountResponse {
            id: self.id,
            account: self.account,
            action: self.action,
            result: self.result,
            accounts: self.accounts,
        })
    }
}
