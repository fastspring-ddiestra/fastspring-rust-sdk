use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct QuotesClient {
    pub http_client: HttpClient,
}

impl QuotesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a list of your quotes.
    ///
    /// # Arguments
    ///
    /// * `created_email` - Email address of the user who created the quote.
    /// * `only_quote_id` - If set to `true`, only the quote ID is returned in the response.
    /// * `statuses` - Filter results by specific status values.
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
    ///         .quotes
    ///         .list(
    ///             &QuotesListQueryRequest {
    ///                 created_email: Some("jane.doe@example.com".to_string()),
    ///                 only_quote_id: Some(true),
    ///                 statuses: vec![],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &QuotesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListAllQuotesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "quotes",
                None,
                QueryBuilder::new()
                    .string("createdEmail", request.created_email.clone())
                    .bool("onlyQuoteId", request.only_quote_id.clone())
                    .serialize_array("statuses", request.statuses.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a new quote with an open status.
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
    ///         .quotes
    ///         .create(
    ///             &CreateQuoteRequest {
    ///                 items: vec![CreateQuoteRequestItemsItem {
    ///                     product: "add-on-subscription".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 name: "Name of the quote".to_string(),
    ///                 recipient: CreateQuoteRequestRecipient {
    ///                     email: "jane.doe@example.com".to_string(),
    ///                     first: "Jane".to_string(),
    ///                     last: "Doe".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 recipient_address: CreateQuoteRequestRecipientAddress {
    ///                     country: "US".to_string(),
    ///                     postal_code: "12345".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 coupon: None,
    ///                 currency: None,
    ///                 expiration_date_days: None,
    ///                 fulfillment_term: None,
    ///                 notes: None,
    ///                 net_terms_days: None,
    ///                 tags: None,
    ///                 tax_id: None,
    ///                 source: None,
    ///                 source_ip: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateQuoteRequest,
        options: Option<RequestOptions>,
    ) -> Result<Quote, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "quotes",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the details of an existing quote with the given `quote_id`.
    ///
    /// # Arguments
    ///
    /// * `quote_id` - A unique identifier for the quote.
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
    ///         .quotes
    ///         .retrieve(&"AB1CD23EFG45H6IJKLMNOPQ78R9S".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        quote_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Quote, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("quotes/{}", quote_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates an existing quote with the given `quote_id` by setting the values of the request body passed. Any properties not provided will be left unchanged.
    ///
    /// # Arguments
    ///
    /// * `quote_id` - A unique identifier for the quote.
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
    ///         .quotes
    ///         .update(
    ///             &"AB1CD23EFG45H6IJKLMNOPQ78R9S".to_string(),
    ///             &UpdateQuoteRequest {
    ///                 currency: "USD".to_string(),
    ///                 expiration_date_days: 30,
    ///                 fulfillment_term: UpdateQuoteRequestFulfillmentTerm::OnPayment,
    ///                 items: vec![UpdateQuoteRequestItemsItem {
    ///                     product: "add-on-subscription".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 name: "Name of the quote".to_string(),
    ///                 recipient: UpdateQuoteRequestRecipient {
    ///                     email: "jane.doe@example.com".to_string(),
    ///                     first: "Jane".to_string(),
    ///                     last: "Doe".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 recipient_address: UpdateQuoteRequestRecipientAddress {
    ///                     country: "US".to_string(),
    ///                     postal_code: "12345".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 coupon: None,
    ///                 notes: None,
    ///                 net_terms_days: None,
    ///                 status: None,
    ///                 tags: None,
    ///                 tax_id: None,
    ///                 source: None,
    ///                 source_ip: None,
    ///                 invoice_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        quote_id: &str,
        request: &UpdateQuoteRequest,
        options: Option<RequestOptions>,
    ) -> Result<Quote, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("quotes/{}", quote_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cancels a quote with the given `quote_id` and sets the status to `CANCELED`. Once canceled, the quote link is no longer available.
    ///
    /// # Arguments
    ///
    /// * `quote_id` - A unique identifier for the quote.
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
    ///         .quotes
    ///         .cancel(&"AB1CD23EFG45H6IJKLMNOPQ78R9S".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn cancel(
        &self,
        quote_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Quote, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("quotes/{}/cancel", quote_id),
                None,
                None,
                options,
            )
            .await
    }
}
