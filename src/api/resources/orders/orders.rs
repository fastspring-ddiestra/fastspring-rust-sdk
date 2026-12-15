use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct OrdersClient {
    pub http_client: HttpClient,
}

impl OrdersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a list of your orders by order ID.
    ///
    /// # Arguments
    ///
    /// * `begin` - Filters results to include transactions after the specified begin date (in YYYY-MM-DD format). Must be at least one day before the specified end date.
    /// * `days` - Filters results to include transactions within a certain time frame.
    /// * `end` - Filters results to include transactions before the specified end date (in YYYY-MM-DD format).
    /// * `limit` - Limits the number of order records returned per page (default is 50 records).
    /// * `page` - Specifies the page number of results to be returned; used together with limit to control pagination.
    /// * `products` - Filters results to include only transactions involving the specified product path(s).
    /// * `rebill` - Filters results to include or exclude subscription rebill transactions.
    ///
    /// If `true`, the results will include subscription rebill transactions.
    ///
    /// If `false`, the results will exclude subscription rebill transactions.
    /// * `returns` - Filters results to include orders with or without returns; response includes returns array with return IDs where applicable.
    /// * `scope` - Filters results to include live transactions, test transactions, or both.
    /// * `status` - Filters results by transaction status.
    ///
    /// `completed` = successful orders
    ///
    /// `canceled` = declined orders
    ///
    /// `failed` = transaction failed to complete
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
    ///         .orders
    ///         .list(
    ///             &OrdersListQueryRequest {
    ///                 begin: Some("2025-01-01".to_string()),
    ///                 end: Some("2025-01-31".to_string()),
    ///                 products: Some("furious-falcon".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &OrdersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAllOrders, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "orders",
                None,
                QueryBuilder::new()
                    .string("begin", request.begin.clone())
                    .int("days", request.days.clone())
                    .string("end", request.end.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .string("products", request.products.clone())
                    .bool("rebill", request.rebill.clone())
                    .bool("returns", request.returns.clone())
                    .serialize("scope", request.scope.clone())
                    .serialize("status", request.status.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Updates order tags and attributes.
    ///
    /// Active subscriptions with these attributes will automatically update to reflect the new tags and attributes.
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
    ///         .orders
    ///         .update(
    ///             &UpdateOrderTagsRequest {
    ///                 orders: vec![UpdateOrderTagsRequestOrdersItem {
    ///                     order: "abcDEFgHiJklM1N-3OP9q".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &UpdateOrderTagsRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateOrderTagsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "orders",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the details of an order with the given `order_id`.
    ///
    /// If you specify multiple order IDs in the request, the response will return an array with each order object.
    ///
    /// # Arguments
    ///
    /// * `order_id` - Unique identifier for the order.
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
    ///         .orders
    ///         .retrieve(&"abcDEFgHiJklM1N-3OP9q".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        order_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetOrdersById, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("orders/{}", order_id),
                None,
                None,
                options,
            )
            .await
    }
}
