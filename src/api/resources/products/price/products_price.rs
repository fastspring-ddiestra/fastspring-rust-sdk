use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PriceClient {
    pub http_client: HttpClient,
}

impl PriceClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns all prices for all products, including product discount details.
    ///
    /// # Arguments
    ///
    /// * `country` - The country for which the product price is being requested. This helps filter pricing based on the country's specific pricing rules or regional offers (e.g., "US", "DE").
    /// * `currency` - The currency in which the product price should be displayed. This allows the system to return the price in a specific currency (e.g., "USD", "EUR").
    /// * `limit` - Limits the number of objects returned per page (default limit is 50).
    /// * `page` - Specifies the page number of results to be returned; used together with limit to control pagination.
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
    ///         .products
    ///         .price
    ///         .list(
    ///             &ProductsPriceListQueryRequest {
    ///                 country: Some("US".to_string()),
    ///                 currency: Some("USD".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &ProductsPriceListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAllProductPriceSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "products/price",
                None,
                QueryBuilder::new()
                    .string("country", request.country.clone())
                    .string("currency", request.currency.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Retrieves prices for a specific product with the given `product_path`, including product discount details.
    ///
    /// # Arguments
    ///
    /// * `product_path` - Unique identifier to reference a specific product, also known as the product path ID.
    /// * `country` - The country for which the product price is being requested. This helps filter pricing based on the country's specific pricing rules or regional offers (e.g., "US", "DE").
    /// * `currency` - The currency in which the product price should be displayed. This allows the system to return the price in a specific currency (e.g., "USD", "EUR").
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
    ///         .products
    ///         .price
    ///         .retrieve(
    ///             &"basic-laptop".to_string(),
    ///             &ProductsPriceRetrieveQueryRequest {
    ///                 country: Some("US".to_string()),
    ///                 currency: Some("USD".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        product_path: &str,
        request: &ProductsPriceRetrieveQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetProductPriceSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("products/price/{}", product_path),
                None,
                QueryBuilder::new()
                    .string("country", request.country.clone())
                    .string("currency", request.currency.clone())
                    .build(),
                options,
            )
            .await
    }
}
