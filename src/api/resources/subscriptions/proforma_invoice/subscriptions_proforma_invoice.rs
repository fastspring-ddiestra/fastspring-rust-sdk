use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ProformaInvoiceClient {
    pub http_client: HttpClient,
}

impl ProformaInvoiceClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates a new proforma invoice that reflects changes you want to make to a subscription.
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
    ///         .proforma_invoice
    ///         .create(
    ///             &CreateProformaInvoiceRequest {
    ///                 subscription: "1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///                 product: "subscription1monthly".to_string(),
    ///                 prorate: false,
    ///                 quantity: 2,
    ///                 language: None,
    ///                 pricing: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateProformaInvoiceRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProformaCreateInvoiceResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "subscriptions/proformaInvoice",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves a proforma invoice for the given `subscription_id`.
    ///
    /// The invoice FastSpring returns provides an estimate of charges for the upcoming billing period, without taking into account any proposed changes to the plan.
    ///
    /// # Arguments
    ///
    /// * `subscription_id` - Unique identifier for the subscription.
    /// * `lang` - Specify the language for the proforma invoice content. If not provided, defaults to the subscription's language or 'en'.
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
    ///         .proforma_invoice
    ///         .retrieve(
    ///             &"1abc2DE_FGhIjKLm3NoPQR".to_string(),
    ///             &SubscriptionsProformaInvoiceRetrieveQueryRequest {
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
        request: &SubscriptionsProformaInvoiceRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProformaInvoiceResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("subscriptions/proformaInvoice/{}", subscription_id),
                None,
                QueryBuilder::new()
                    .serialize("lang", request.lang.clone())
                    .build(),
                options,
            )
            .await
    }
}
