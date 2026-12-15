pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OrdersListQueryRequest {
    /// Filters results to include transactions after the specified begin date (in YYYY-MM-DD format). Must be at least one day before the specified end date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Filters results to include transactions within a certain time frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    /// Filters results to include transactions before the specified end date (in YYYY-MM-DD format).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Limits the number of order records returned per page (default is 50 records).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Specifies the page number of results to be returned; used together with limit to control pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Filters results to include only transactions involving the specified product path(s).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    /// Filters results to include or exclude subscription rebill transactions.
    ///
    /// If `true`, the results will include subscription rebill transactions.
    ///
    /// If `false`, the results will exclude subscription rebill transactions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebill: Option<bool>,
    /// Filters results to include orders with or without returns; response includes returns array with return IDs where applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returns: Option<bool>,
    /// Filters results to include live transactions, test transactions, or both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ListOrdersRequestScope>,
    /// Filters results by transaction status.
    ///
    /// `completed` = successful orders
    ///
    /// `canceled` = declined orders
    ///
    /// `failed` = transaction failed to complete
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListOrdersRequestStatus>,
}

impl OrdersListQueryRequest {
    pub fn builder() -> OrdersListQueryRequestBuilder {
        <OrdersListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OrdersListQueryRequestBuilder {
    begin: Option<String>,
    days: Option<i64>,
    end: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
    products: Option<String>,
    rebill: Option<bool>,
    returns: Option<bool>,
    scope: Option<ListOrdersRequestScope>,
    status: Option<ListOrdersRequestStatus>,
}

impl OrdersListQueryRequestBuilder {
    pub fn begin(mut self, value: impl Into<String>) -> Self {
        self.begin = Some(value.into());
        self
    }

    pub fn days(mut self, value: i64) -> Self {
        self.days = Some(value);
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn products(mut self, value: impl Into<String>) -> Self {
        self.products = Some(value.into());
        self
    }

    pub fn rebill(mut self, value: bool) -> Self {
        self.rebill = Some(value);
        self
    }

    pub fn returns(mut self, value: bool) -> Self {
        self.returns = Some(value);
        self
    }

    pub fn scope(mut self, value: ListOrdersRequestScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn status(mut self, value: ListOrdersRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OrdersListQueryRequest`].
    pub fn build(self) -> Result<OrdersListQueryRequest, BuildError> {
        Ok(OrdersListQueryRequest {
            begin: self.begin,
            days: self.days,
            end: self.end,
            limit: self.limit,
            page: self.page,
            products: self.products,
            rebill: self.rebill,
            returns: self.returns,
            scope: self.scope,
            status: self.status,
        })
    }
}
