use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod response;
pub use response::ResponseClient;
pub struct CancelSurveyClient {
    pub http_client: HttpClient,
    pub response: ResponseClient,
}

impl CancelSurveyClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            response: ResponseClient::new(config.clone())?,
        })
    }

    /// Retrieves the cancel survey state for a specific `subscriptionId`.
    /// - If the subscription is **active**, returns the full list of cancel reasons for display.
    ///
    /// - If the subscription is **already canceled**, returns the selected reason, feedback, and language used during cancellation.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier of the subscription.
    /// * `lang` - Language code for localization.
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
    ///         .retrieve(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &SubscriptionsCancelSurveyRetrieveQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        subscription_id: &str,
        request: &SubscriptionsCancelSurveyRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<CancelSurveyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/cancelSurvey/reasons/{}", subscription_id),
                None,
                QueryBuilder::new()
                    .serialize("lang", request.lang.clone())
                    .build(),
                options,
            )
            .await
    }
}
