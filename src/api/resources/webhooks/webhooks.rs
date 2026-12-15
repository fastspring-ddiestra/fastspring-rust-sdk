use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct WebhooksClient {
    pub http_client: HttpClient,
}

impl WebhooksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Updates the HMAC secret for a webhook endpoint.
    ///
    ///
    /// The HMAC secret is a key used to create an encrypted hash of the webhook payload, ensuring the integrity and authenticity of messages sent to your webhook URL.
    ///
    ///
    /// Ensure your server can decrypt messages with the new HMAC key before
    /// updating. Discard the old HMAC secret after the update is completed.
    ///
    ///
    /// Visit our [Message Security](https://developer.fastspring.com/reference/message-security) section for more details on how to use this HMAC secret.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .webhooks
    ///         .update_key_secret(
    ///             &UpdateKeySecretWebhooksRequest {
    ///                 url: "https://example.com/webhook-endpoint".to_string(),
    ///                 hmac_secret: "newHmacSecret123456789".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_key_secret(
        &self,
        request: &UpdateKeySecretWebhooksRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateKeySecretWebhooksResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "webhooks/keys",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
