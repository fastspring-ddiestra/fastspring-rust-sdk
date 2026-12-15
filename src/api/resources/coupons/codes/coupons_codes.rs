use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct CodesClient {
    pub http_client: HttpClient,
}

impl CodesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns all codes associated with a coupon.
    ///
    /// **Note:** Use this endpoint to retrieve the full list of codes for
    /// coupons with more than 1,000 codes. The `GET /coupons/{coupon_id}`
    /// endpoint returns a maximum of 1,000 codes.
    ///
    /// # Arguments
    ///
    /// * `coupon_id` - The unique path identifier for the coupon.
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
    ///         .coupons
    ///         .codes
    ///         .list(&"summer-sale-2026".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        coupon_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CouponCodesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("coupons/{}/codes", coupon_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Permanently deletes all codes for a coupon.
    ///
    /// **Warning:** After this operation, the coupon will have no active
    /// codes and cannot be applied at checkout until new codes are added
    /// via `POST /coupons/{coupon_id}`.
    ///
    /// # Arguments
    ///
    /// * `coupon_id` - The unique path identifier for the coupon.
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
    ///         .coupons
    ///         .codes
    ///         .delete(&"summer-sale-2026".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        coupon_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteCodesSuccessResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("coupons/{}/codes", coupon_id),
                None,
                None,
                options,
            )
            .await
    }
}
