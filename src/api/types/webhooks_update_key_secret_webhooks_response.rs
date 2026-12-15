pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateKeySecretWebhooksResponse {
    /// The URL of the webhook endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The action performed by the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl UpdateKeySecretWebhooksResponse {
    pub fn builder() -> UpdateKeySecretWebhooksResponseBuilder {
        <UpdateKeySecretWebhooksResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateKeySecretWebhooksResponseBuilder {
    url: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl UpdateKeySecretWebhooksResponseBuilder {
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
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

    /// Consumes the builder and constructs a [`UpdateKeySecretWebhooksResponse`].
    pub fn build(self) -> Result<UpdateKeySecretWebhooksResponse, BuildError> {
        Ok(UpdateKeySecretWebhooksResponse {
            url: self.url,
            action: self.action,
            result: self.result,
        })
    }
}
