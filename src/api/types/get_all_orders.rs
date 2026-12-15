pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAllOrders {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The page number of results returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The limit of how many objects were returned per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The next page number of results returned.
    #[serde(rename = "nextPage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<i64>,
    /// The total number of order IDs returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// Either a list of order ID strings (when the call was made with no filter parameters) or a list of full order objects (when the call was made with filters such as `begin`/`end` or `days`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<GetAllOrdersOrdersItem>>,
}

impl GetAllOrders {
    pub fn builder() -> GetAllOrdersBuilder {
        <GetAllOrdersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllOrdersBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    total: Option<i64>,
    orders: Option<Vec<GetAllOrdersOrdersItem>>,
}

impl GetAllOrdersBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn next_page(mut self, value: i64) -> Self {
        self.next_page = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn orders(mut self, value: Vec<GetAllOrdersOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllOrders`].
    pub fn build(self) -> Result<GetAllOrders, BuildError> {
        Ok(GetAllOrders {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            total: self.total,
            orders: self.orders,
        })
    }
}
