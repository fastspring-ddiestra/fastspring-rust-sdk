use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct ResponseClient {
    pub http_client: HttpClient,
}

impl ResponseClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates or updates a cancel survey for a subscription.
    ///
    /// Either `reasonId` or `reasonName` can be provided, but `reasonId` takes precedence.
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
    ///         .cancel_survey
    ///         .response
    ///         .create(
    ///             &CreateResponseRequest {
    ///                 subscription: "aBCDE12fGH3iJkL4mNOpqr".to_string(),
    ///                 cancel_survey: CreateResponseRequestCancelSurvey {
    ///                     reason_id: CreateResponseRequestCancelSurveyReasonId::One,
    ///                     reason_name: None,
    ///                     feedback_text: None,
    ///                     lang: None,
    ///                 },
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateResponseRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateResponseResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/cancelSurvey/response",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a paginated list of cancel survey responses submitted within a specific date range.
    ///
    /// Results can be filtered by `startDate`, `endDate`, and optionally by `productPath`.
    ///
    /// Supports sorting by `creationTime` or `reasonId`, in ascending or descending order.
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
    ///         .cancel_survey
    ///         .response
    ///         .query(
    ///             &QueryResponseRequest {
    ///                 start_date: "2025-01-01T00:00:00Z".to_string(),
    ///                 end_date: "2026-01-31T23:59:59Z".to_string(),
    ///                 pagination: QueryResponseRequestPagination {
    ///                     limit: 30,
    ///                     offset: 0,
    ///                     ..Default::default()
    ///                 },
    ///                 product_path: None,
    ///                 sorting: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn query(
        &self,
        request: &QueryResponseRequest,
        options: Option<RequestOptions>,
    ) -> Result<QueryResponseResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/cancelSurvey/response/query",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
