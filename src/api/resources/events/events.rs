use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct EventsClient {
    pub http_client: HttpClient,
}

impl EventsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a list of processed events within a specific time range.
    ///
    /// # Arguments
    ///
    /// * `days` - The number of days for which the data is requested, with a maximum of 30 days. The /events endpoint does not return events that are more than 30 days old. Send either `days` or `begin`; when `days` is present it takes precedence and `begin`/`end` are ignored. Without either, the API returns 200 with `result` `error` ("Begin required.").
    /// * `begin` - Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    /// * `end` - Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    /// * `webhook` - Filter events by webhook endpoint ID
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
    ///         .events
    ///         .list_processed(
    ///             &ListProcessedQueryRequest {
    ///                 begin: Some("2025-01-01".to_string()),
    ///                 end: Some("2025-01-31".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_processed(
        &self,
        request: &ListProcessedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetEventsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "events/processed",
                None,
                QueryBuilder::new()
                    .int("days", request.days.clone())
                    .string("begin", request.begin.clone())
                    .string("end", request.end.clone())
                    .string("webhook", request.webhook.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a list of unprocessed events within a specific time range.
    ///
    /// After you retrieve a missed event, you can mark it as processed by posting to the `/events` endpoint.
    ///
    /// # Arguments
    ///
    /// * `days` - The number of days for which the data is requested, with a maximum of 30 days. The /events endpoint does not return events that are more than 30 days old. Send either `days` or `begin`; when `days` is present it takes precedence and `begin`/`end` are ignored. Without either, the API returns 200 with `result` `error` ("Begin required.").
    /// * `begin` - Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    /// * `end` - Filter boundary date. Accepts two formats:
    /// - Date string: YYYY-MM-DD (e.g., 2025-01-15)
    /// - Epoch milliseconds: Unix timestamp in milliseconds (e.g., 1705276800000)
    /// * `webhook` - Filter events by webhook endpoint ID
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
    ///         .events
    ///         .list_unprocessed(
    ///             &ListUnprocessedQueryRequest {
    ///                 begin: Some("2025-01-01".to_string()),
    ///                 end: Some("2025-01-31".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_unprocessed(
        &self,
        request: &ListUnprocessedQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetEventsResponseUnprocessed, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "events/unprocessed",
                None,
                QueryBuilder::new()
                    .int("days", request.days.clone())
                    .string("begin", request.begin.clone())
                    .string("end", request.end.clone())
                    .string("webhook", request.webhook.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Marks an event with the given `event_id` as either **processed** or **unprocessed**.
    ///
    /// # Arguments
    ///
    /// * `event_id` - The unique identifier for the event.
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
    ///         .events
    ///         .update(
    ///             &"ABCDEFGHIJK1LMNOPQR2STUV3WXYZAB".to_string(),
    ///             &UpdateasingleeventRequest { processed: true },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        event_id: &str,
        request: &UpdateasingleeventRequest,
        options: Option<RequestOptions>,
    ) -> Result<EventsUpdateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("events/{}", event_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
