use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct ReturnsClient {
    pub http_client: HttpClient,
}

impl ReturnsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates an order return request for full, partial, or combined refunds and returns processing details for each requested return.
    ///
    /// Use the **Examples** dropdown in the **Try It!** panel to select a request body:
    ///
    ///
    /// | Example           | Description                                                                                         |
    /// |-------------------|-----------------------------------------------------------------------------------------------------|
    /// | **Full return**   | Submits a full refund for the specified order, returning 100% of its value without item‑level details. |
    /// | **Partial return**| Issues a partial refund for the specified order, refunding only the listed items and amounts.       |
    /// | **Combined return**| Mixes modes: one order is fully refunded, while another gets a partial refund on specified items.  |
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
    ///         .returns
    ///         .create(
    ///             &PostReturnsRequest {
    ///                 returns: vec![PostReturnsRequestReturnsItem {
    ///                     order: "abCdE1FGH2Hij3KLMnOpqR".to_string(),
    ///                     reason: Some(PostReturnsRequestReturnsItemReason::DuplicateOrder),
    ///                     note: Some("As requested by customer".to_string()),
    ///                     notification: Some(PostReturnsRequestReturnsItemNotification::Original),
    ///                     refund_type: Some(PostReturnsRequestReturnsItemRefundType::Full),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &PostReturnsRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostReturnsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "returns",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the details of one or more returns.
    ///
    /// # Arguments
    ///
    /// * `return_id` - Unique identifier to reference a specific return.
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
    ///         .returns
    ///         .retrieve(&"aBCDE12fGH3iJkL4mNOpqr".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        return_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetReturnsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("returns/{}", return_id),
                None,
                None,
                options,
            )
            .await
    }
}
