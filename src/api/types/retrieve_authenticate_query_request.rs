pub use crate::prelude::*;

/// Query parameters for retrieveAuthenticate
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveAuthenticateQueryRequest {
    /// Duration in minutes for the authenticated session. Minimum 1, maximum 44640 (31 days), default 1440 (24 hours).
    #[serde(rename = "sessionExpireMinutes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_expire_minutes: Option<i64>,
}

impl RetrieveAuthenticateQueryRequest {
    pub fn builder() -> RetrieveAuthenticateQueryRequestBuilder {
        <RetrieveAuthenticateQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveAuthenticateQueryRequestBuilder {
    session_expire_minutes: Option<i64>,
}

impl RetrieveAuthenticateQueryRequestBuilder {
    pub fn session_expire_minutes(mut self, value: i64) -> Self {
        self.session_expire_minutes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveAuthenticateQueryRequest`].
    pub fn build(self) -> Result<RetrieveAuthenticateQueryRequest, BuildError> {
        Ok(RetrieveAuthenticateQueryRequest {
            session_expire_minutes: self.session_expire_minutes,
        })
    }
}
