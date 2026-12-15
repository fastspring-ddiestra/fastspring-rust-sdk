pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AccountsListQueryRequest {
    /// Only return accounts with the given email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Only return accounts with the given custom lookup key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
    /// Only return accounts with the given global lookup key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
    /// Only return accounts with the given order ID.
    #[serde(rename = "orderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// Only return accounts with the given order reference.
    #[serde(rename = "orderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_reference: Option<String>,
    /// Only return accounts with the given subscription ID.
    #[serde(rename = "subscriptionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<String>,
    /// Only return accounts with the given product ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    /// Only return accounts with subscriptions in the corresponding state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<ListAccountsRequestSubscriptions>,
    /// Only return accounts that include refunds. You can only pass the value 'true' for this parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunds: Option<String>,
    /// A limit on the number of objects to be returned per page (default limit is 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub limit: Option<f64>,
    /// Specify which page of results should be returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub page: Option<f64>,
}

impl AccountsListQueryRequest {
    pub fn builder() -> AccountsListQueryRequestBuilder {
        <AccountsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AccountsListQueryRequestBuilder {
    email: Option<String>,
    custom: Option<String>,
    global: Option<String>,
    order_id: Option<String>,
    order_reference: Option<String>,
    subscription_id: Option<String>,
    products: Option<String>,
    subscriptions: Option<ListAccountsRequestSubscriptions>,
    refunds: Option<String>,
    limit: Option<f64>,
    page: Option<f64>,
}

impl AccountsListQueryRequestBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn custom(mut self, value: impl Into<String>) -> Self {
        self.custom = Some(value.into());
        self
    }

    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    pub fn order_id(mut self, value: impl Into<String>) -> Self {
        self.order_id = Some(value.into());
        self
    }

    pub fn order_reference(mut self, value: impl Into<String>) -> Self {
        self.order_reference = Some(value.into());
        self
    }

    pub fn subscription_id(mut self, value: impl Into<String>) -> Self {
        self.subscription_id = Some(value.into());
        self
    }

    pub fn products(mut self, value: impl Into<String>) -> Self {
        self.products = Some(value.into());
        self
    }

    pub fn subscriptions(mut self, value: ListAccountsRequestSubscriptions) -> Self {
        self.subscriptions = Some(value);
        self
    }

    pub fn refunds(mut self, value: impl Into<String>) -> Self {
        self.refunds = Some(value.into());
        self
    }

    pub fn limit(mut self, value: f64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: f64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AccountsListQueryRequest`].
    pub fn build(self) -> Result<AccountsListQueryRequest, BuildError> {
        Ok(AccountsListQueryRequest {
            email: self.email,
            custom: self.custom,
            global: self.global,
            order_id: self.order_id,
            order_reference: self.order_reference,
            subscription_id: self.subscription_id,
            products: self.products,
            subscriptions: self.subscriptions,
            refunds: self.refunds,
            limit: self.limit,
            page: self.page,
        })
    }
}
