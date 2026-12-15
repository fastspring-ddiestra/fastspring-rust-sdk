use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub mod jobs;
pub use jobs::JobsClient;
pub mod util;
pub use util::UtilClient;
pub mod downloads;
pub use downloads::DownloadsClient;
pub struct V1Client {
    pub http_client: HttpClient,
    pub jobs: JobsClient,
    pub util: UtilClient,
    pub downloads: DownloadsClient,
}

impl V1Client {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            jobs: JobsClient::new(config.clone())?,
            util: UtilClient::new(config.clone())?,
            downloads: DownloadsClient::new(config.clone())?,
        })
    }

    /// Generates a subscription report.
    ///
    /// You can apply filters on date range, country name, product name, and product path. For each filtered variable, you can define the columns you want to include in your report and how to group results.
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
    ///         .data
    ///         .v1
    ///         .generate_subscription_report(
    ///             &GenerateSubscriptionReportRequest {
    ///                 filter: GenerateSubscriptionReportRequestFilter {
    ///                     start_date: "2026-10-01".to_string(),
    ///                     end_date: "2026-10-31".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 report_columns: vec![
    ///                     "product_path".to_string(),
    ///                     "subscribers".to_string(),
    ///                     "mrr".to_string(),
    ///                 ],
    ///                 group_by: vec!["product_path".to_string()],
    ///                 page_count: Some(10),
    ///                 page_number: Some(1),
    ///                 r#async: None,
    ///                 notification_emails: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn generate_subscription_report(
        &self,
        request: &GenerateSubscriptionReportRequest,
        options: Option<RequestOptions>,
    ) -> Result<GenerateSubscriptionReportV1Response, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "data/v1/subscription",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generates a revenue report.
    ///
    /// You can apply filters on date range, country name, product name, and product path. For each filtered variable, you can define the columns you want to include in your report and how to group results.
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
    ///         .data
    ///         .v1
    ///         .generate_revenue_report(
    ///             &GenerateRevenueReportRequest {
    ///                 filter: GenerateRevenueReportRequestFilter {
    ///                     start_date: "2026-10-01".to_string(),
    ///                     end_date: "2026-10-31".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 report_columns: vec!["Product_Path".to_string(), "Income_in_USD".to_string()],
    ///                 group_by: vec!["Product_Path".to_string()],
    ///                 page_count: Some(10),
    ///                 page_number: Some(1),
    ///                 r#async: None,
    ///                 notification_emails: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn generate_revenue_report(
        &self,
        request: &GenerateRevenueReportRequest,
        options: Option<RequestOptions>,
    ) -> Result<GenerateRevenueReportV1Response, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "data/v1/revenue",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
