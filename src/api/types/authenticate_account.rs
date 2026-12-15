pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticateAccount {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<RetrieveAuthenticateAccount>>,
}

impl AuthenticateAccount {
    pub fn builder() -> AuthenticateAccountBuilder {
        <AuthenticateAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticateAccountBuilder {
    accounts: Option<Vec<RetrieveAuthenticateAccount>>,
}

impl AuthenticateAccountBuilder {
    pub fn accounts(mut self, value: Vec<RetrieveAuthenticateAccount>) -> Self {
        self.accounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthenticateAccount`].
    pub fn build(self) -> Result<AuthenticateAccount, BuildError> {
        Ok(AuthenticateAccount {
            accounts: self.accounts,
        })
    }
}
