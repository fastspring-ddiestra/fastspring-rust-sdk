pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsOffersErrorResponse400ProductsItem {
    /// The action performed to retrieve the offers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<GetProductsOffersErrorResponse400ProductsItemError>,
}

impl GetProductsOffersErrorResponse400ProductsItem {
    pub fn builder() -> GetProductsOffersErrorResponse400ProductsItemBuilder {
        <GetProductsOffersErrorResponse400ProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsOffersErrorResponse400ProductsItemBuilder {
    action: Option<String>,
    product: Option<String>,
    result: Option<String>,
    error: Option<GetProductsOffersErrorResponse400ProductsItemError>,
}

impl GetProductsOffersErrorResponse400ProductsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: GetProductsOffersErrorResponse400ProductsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsOffersErrorResponse400ProductsItem`].
    pub fn build(self) -> Result<GetProductsOffersErrorResponse400ProductsItem, BuildError> {
        Ok(GetProductsOffersErrorResponse400ProductsItem {
            action: self.action,
            product: self.product,
            result: self.result,
            error: self.error,
        })
    }
}
