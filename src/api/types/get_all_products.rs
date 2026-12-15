pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAllProducts {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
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
    /// The total number of product paths returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    /// List of product paths.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<Vec<String>>,
}

impl GetAllProducts {
    pub fn builder() -> GetAllProductsBuilder {
        <GetAllProductsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAllProductsBuilder {
    action: Option<String>,
    result: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
    next_page: Option<i64>,
    total: Option<i64>,
    products: Option<Vec<String>>,
}

impl GetAllProductsBuilder {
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

    pub fn products(mut self, value: Vec<String>) -> Self {
        self.products = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAllProducts`].
    pub fn build(self) -> Result<GetAllProducts, BuildError> {
        Ok(GetAllProducts {
            action: self.action,
            result: self.result,
            page: self.page,
            limit: self.limit,
            next_page: self.next_page,
            total: self.total,
            products: self.products,
        })
    }
}
