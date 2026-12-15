use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct CotermClient {
    pub http_client: HttpClient,
}

impl CotermClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates a new co-term group for eligible subscriptions under the same account.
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
    ///         .subscriptions
    ///         .coterm
    ///         .create(
    ///             &CreateCoTermGroupRequest {
    ///                 account_id: "Mn7Op8Qr9St0Uv1Wx2Yz3A".to_string(),
    ///                 co_term_group: CreateCoTermGroupRequestCoTermGroup {
    ///                     ..Default::default()
    ///                 },
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateCoTermGroupRequest,
        options: Option<RequestOptions>,
    ) -> Result<CoTermCreateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/coterm",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves details for a specific co-term group using its ID.
    ///
    /// # Arguments
    ///
    /// * `coterm_group_id` - Unique identifier for the co-term group.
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
    ///         .subscriptions
    ///         .coterm
    ///         .retrieve(&"X_yZ1a2Bc3De4Fg5Hi6JkL".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        coterm_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CoTermDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/coterm/{}", coterm_group_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Add or remove subscriptions from an existing co-term group.
    ///
    /// Use the `action` parameter to specify "ADD" or "REMOVE".
    ///
    /// # Arguments
    ///
    /// * `coterm_group_id` - Unique identifier for the co-term group.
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
    ///         .subscriptions
    ///         .coterm
    ///         .update(
    ///             &"X_yZ1a2Bc3De4Fg5Hi6JkL".to_string(),
    ///             &UpdateCoTermGroupRequest {
    ///                 action: UpdateCoTermGroupRequestAction::Add,
    ///                 subscriptions: vec!["Fg2Hi3Jk4Lm5No6Pq7Rs8T".to_string()],
    ///                 display_name: None,
    ///                 preview: None,
    ///                 prorate: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        coterm_group_id: &str,
        request: &UpdateCoTermGroupRequest,
        options: Option<RequestOptions>,
    ) -> Result<CoTermUpdateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/coterm/{}", coterm_group_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Dissolves the co-term group.
    ///
    /// Subscriptions are ungrouped and their status is set to "Opted Out". This does not cancel the subscriptions, only the grouping.
    ///
    /// # Arguments
    ///
    /// * `coterm_group_id` - Unique identifier for the co-term group.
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
    ///         .subscriptions
    ///         .coterm
    ///         .delete(&"X_yZ1a2Bc3De4Fg5Hi6JkL".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        coterm_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CoTermDeleteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("subscriptions/coterm/{}", coterm_group_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Calculates proration, tax, and next charge amounts for a co-term group without executing the changes.
    ///
    /// # Arguments
    ///
    /// * `coterm_group_id` - Unique identifier for the co-term group.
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
    ///         .subscriptions
    ///         .coterm
    ///         .estimate(&"X_yZ1a2Bc3De4Fg5Hi6JkL".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn estimate(
        &self,
        coterm_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CoTermEstimateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/coterm/{}/estimate", coterm_group_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Finalizes the co-term group and applies billing changes.
    ///
    /// This operation generates an Order ID and returns the new aligned billing period dates for the group.
    ///
    /// # Arguments
    ///
    /// * `coterm_group_id` - Unique identifier for the co-term group.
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
    ///         .subscriptions
    ///         .coterm
    ///         .execute(&"X_yZ1a2Bc3De4Fg5Hi6JkL".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn execute(
        &self,
        coterm_group_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CoTermExecutionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("subscriptions/coterm/{}/execute", coterm_group_id),
                None,
                None,
                options,
            )
            .await
    }
}
