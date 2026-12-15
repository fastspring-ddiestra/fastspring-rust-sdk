pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveAuthenticateAccount {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The unique account identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The timestamp of when the authenticated URL expires (<a href="https://www.iso.org/iso-8601-date-and-time-format.html">ISO 8601</a>). The API returns it without a time zone offset (for example `2026-11-26T11:23:08.31`), so it isn't typed as `date-time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    /// The URL of a customer's Account Management Portal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl RetrieveAuthenticateAccount {
    pub fn builder() -> RetrieveAuthenticateAccountBuilder {
        <RetrieveAuthenticateAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveAuthenticateAccountBuilder {
    action: Option<String>,
    result: Option<String>,
    account: Option<String>,
    expires: Option<String>,
    url: Option<String>,
}

impl RetrieveAuthenticateAccountBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn expires(mut self, value: impl Into<String>) -> Self {
        self.expires = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveAuthenticateAccount`].
    pub fn build(self) -> Result<RetrieveAuthenticateAccount, BuildError> {
        Ok(RetrieveAuthenticateAccount {
            action: self.action,
            result: self.result,
            account: self.account,
            expires: self.expires,
            url: self.url,
        })
    }
}
