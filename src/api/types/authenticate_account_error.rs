pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticateAccountError {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<AuthenticateAccountError400>>,
}

impl AuthenticateAccountError {
    pub fn builder() -> AuthenticateAccountErrorBuilder {
        <AuthenticateAccountErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticateAccountErrorBuilder {
    accounts: Option<Vec<AuthenticateAccountError400>>,
}

impl AuthenticateAccountErrorBuilder {
    pub fn accounts(mut self, value: Vec<AuthenticateAccountError400>) -> Self {
        self.accounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthenticateAccountError`].
    pub fn build(self) -> Result<AuthenticateAccountError, BuildError> {
        Ok(AuthenticateAccountError {
            accounts: self.accounts,
        })
    }
}
