pub use crate::prelude::*;

/// Detailed error messages for the invalid fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BadRequestErrorBodyError {
    /// Error message related to the URL field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Error message related to the HMAC secret.
    #[serde(rename = "hmacSecret")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hmac_secret: Option<String>,
}

impl BadRequestErrorBodyError {
    pub fn builder() -> BadRequestErrorBodyErrorBuilder {
        <BadRequestErrorBodyErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BadRequestErrorBodyErrorBuilder {
    url: Option<String>,
    hmac_secret: Option<String>,
}

impl BadRequestErrorBodyErrorBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn hmac_secret(mut self, value: impl Into<String>) -> Self {
        self.hmac_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BadRequestErrorBodyError`].
    pub fn build(self) -> Result<BadRequestErrorBodyError, BuildError> {
        Ok(BadRequestErrorBodyError {
            url: self.url,
            hmac_secret: self.hmac_secret,
        })
    }
}
