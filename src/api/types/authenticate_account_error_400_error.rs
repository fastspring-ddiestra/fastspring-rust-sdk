pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticateAccountError400Error {
    /// A message describing the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

impl AuthenticateAccountError400Error {
    pub fn builder() -> AuthenticateAccountError400ErrorBuilder {
        <AuthenticateAccountError400ErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticateAccountError400ErrorBuilder {
    account: Option<String>,
}

impl AuthenticateAccountError400ErrorBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthenticateAccountError400Error`].
    pub fn build(self) -> Result<AuthenticateAccountError400Error, BuildError> {
        Ok(AuthenticateAccountError400Error {
            account: self.account,
        })
    }
}
