pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductErrorResponse400ProductsItem {
    /// The action performed to delete the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<DeleteProductErrorResponse400ProductsItemError>,
}

impl DeleteProductErrorResponse400ProductsItem {
    pub fn builder() -> DeleteProductErrorResponse400ProductsItemBuilder {
        <DeleteProductErrorResponse400ProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductErrorResponse400ProductsItemBuilder {
    action: Option<String>,
    product: Option<String>,
    result: Option<String>,
    error: Option<DeleteProductErrorResponse400ProductsItemError>,
}

impl DeleteProductErrorResponse400ProductsItemBuilder {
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

    pub fn error(mut self, value: DeleteProductErrorResponse400ProductsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteProductErrorResponse400ProductsItem`].
    pub fn build(self) -> Result<DeleteProductErrorResponse400ProductsItem, BuildError> {
        Ok(DeleteProductErrorResponse400ProductsItem {
            action: self.action,
            product: self.product,
            result: self.result,
            error: self.error,
        })
    }
}
