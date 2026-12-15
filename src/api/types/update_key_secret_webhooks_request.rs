pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateKeySecretWebhooksRequest {
    /// The URL associated with the webhook endpoint.
    #[serde(default)]
    pub url: String,
    /// The new HMAC secret key for signing webhook payloads.
    #[serde(rename = "hmacSecret")]
    #[serde(default)]
    pub hmac_secret: String,
}

impl UpdateKeySecretWebhooksRequest {
    pub fn builder() -> UpdateKeySecretWebhooksRequestBuilder {
        <UpdateKeySecretWebhooksRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateKeySecretWebhooksRequestBuilder {
    url: Option<String>,
    hmac_secret: Option<String>,
}

impl UpdateKeySecretWebhooksRequestBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn hmac_secret(mut self, value: impl Into<String>) -> Self {
        self.hmac_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateKeySecretWebhooksRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](UpdateKeySecretWebhooksRequestBuilder::url)
    /// - [`hmac_secret`](UpdateKeySecretWebhooksRequestBuilder::hmac_secret)
    pub fn build(self) -> Result<UpdateKeySecretWebhooksRequest, BuildError> {
        Ok(UpdateKeySecretWebhooksRequest {
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            hmac_secret: self
                .hmac_secret
                .ok_or_else(|| BuildError::missing_field("hmac_secret"))?,
        })
    }
}
