pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticateAccountError400 {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The outcome of the API request, indicating an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AuthenticateAccountError400Error>,
}

impl AuthenticateAccountError400 {
    pub fn builder() -> AuthenticateAccountError400Builder {
        <AuthenticateAccountError400Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticateAccountError400Builder {
    action: Option<String>,
    account: Option<String>,
    result: Option<String>,
    error: Option<AuthenticateAccountError400Error>,
}

impl AuthenticateAccountError400Builder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: AuthenticateAccountError400Error) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthenticateAccountError400`].
    pub fn build(self) -> Result<AuthenticateAccountError400, BuildError> {
        Ok(AuthenticateAccountError400 {
            action: self.action,
            account: self.account,
            result: self.result,
            error: self.error,
        })
    }
}
