use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AccountsClient {
    pub http_client: HttpClient,
}

impl AccountsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a list of your accounts.
    ///
    /// If no parameters are sent, the operation will return an array of account IDs.
    ///
    /// # Arguments
    ///
    /// * `email` - Only return accounts with the given email address.
    /// * `custom` - Only return accounts with the given custom lookup key.
    /// * `global` - Only return accounts with the given global lookup key.
    /// * `order_id` - Only return accounts with the given order ID.
    /// * `order_reference` - Only return accounts with the given order reference.
    /// * `subscription_id` - Only return accounts with the given subscription ID.
    /// * `products` - Only return accounts with the given product ID.
    /// * `subscriptions` - Only return accounts with subscriptions in the corresponding state.
    /// * `refunds` - Only return accounts that include refunds. You can only pass the value 'true' for this parameter.
    /// * `limit` - A limit on the number of objects to be returned per page (default limit is 50).
    /// * `page` - Specify which page of results should be returned.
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
    ///         .accounts
    ///         .list(
    ///             &AccountsListQueryRequest {
    ///                 email: Some("first.last@domain.com".to_string()),
    ///                 custom: Some("customKey".to_string()),
    ///                 global: Some("ab-Cd9e8F6ghiJ-Okl3M3n".to_string()),
    ///                 order_id: Some("aAB0cdefGHiJkL0m8n8OpQ".to_string()),
    ///                 order_reference: Some("ABC230906-7581-30108".to_string()),
    ///                 subscription_id: Some("84a1bCDEf86g_-HijK_LMN".to_string()),
    ///                 products: Some("product-testing".to_string()),
    ///                 refunds: Some("true".to_string()),
    ///                 limit: Some(50.0),
    ///                 page: Some(1.0),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &AccountsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAllAccounts, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "accounts",
                None,
                QueryBuilder::new()
                    .string("email", request.email.clone())
                    .string("custom", request.custom.clone())
                    .string("global", request.global.clone())
                    .string("orderId", request.order_id.clone())
                    .string("orderReference", request.order_reference.clone())
                    .string("subscriptionId", request.subscription_id.clone())
                    .string("products", request.products.clone())
                    .serialize("subscriptions", request.subscriptions.clone())
                    .string("refunds", request.refunds.clone())
                    .float("limit", request.limit.clone())
                    .float("page", request.page.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a new account object.
    ///
    /// When you create an account, we recommend to include the customer's country. Some transactions may fail if you do not include it, as this field is required for specific payment methods.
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
    ///         .accounts
    ///         .create(
    ///             &CreateOneAccountRequest {
    ///                 contact: CreateOneAccountRequestContact {
    ///                     first: "First".to_string(),
    ///                     last: "Last".to_string(),
    ///                     email: "first.last@domain.com".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 language: None,
    ///                 country: None,
    ///                 lookup: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateOneAccountRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateOneAccountResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "accounts",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the details of an account with the given `account_id`.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Unique identifier for the account.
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
    ///         .accounts
    ///         .retrieve(&"abcDEFgHiJklM1N-3OP9q".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        account_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetOneAccount, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("accounts/{}", account_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates an account by setting the values of the parameters passed. Any parameters not provided are left unchanged.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Unique identifier for the account.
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
    ///         .accounts
    ///         .update(
    ///             &"account_id".to_string(),
    ///             &UpdateOneAccountRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        account_id: &str,
        request: &UpdateOneAccountRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateOneAccountResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("accounts/{}", account_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the URL of a customer's Account Management Portal.
    ///
    /// To direct customers to land on the **Subscriptions** tab instead of the **Orders** tab, append <code>#/subscriptions</code> to the URL returned in the API response.
    ///
    /// # Arguments
    ///
    /// * `account_id` - Unique identifier for the account.
    /// * `session_expire_minutes` - Duration in minutes for the authenticated session. Minimum 1, maximum 44640 (31 days), default 1440 (24 hours).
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
    ///         .accounts
    ///         .retrieve_authenticate(
    ///             &"abcDEFgHiJklM1N-3OP9q".to_string(),
    ///             &RetrieveAuthenticateQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve_authenticate(
        &self,
        account_id: &str,
        request: &RetrieveAuthenticateQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AuthenticateAccount, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("accounts/{}/authenticate", account_id),
                None,
                QueryBuilder::new()
                    .int(
                        "sessionExpireMinutes",
                        request.session_expire_minutes.clone(),
                    )
                    .build(),
                options,
            )
            .await
    }
}
