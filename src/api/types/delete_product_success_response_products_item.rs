pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductSuccessResponseProductsItem {
    /// The action performed to delete the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The product path ID that was deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

impl DeleteProductSuccessResponseProductsItem {
    pub fn builder() -> DeleteProductSuccessResponseProductsItemBuilder {
        <DeleteProductSuccessResponseProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductSuccessResponseProductsItemBuilder {
    action: Option<String>,
    result: Option<String>,
    product: Option<String>,
}

impl DeleteProductSuccessResponseProductsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteProductSuccessResponseProductsItem`].
    pub fn build(self) -> Result<DeleteProductSuccessResponseProductsItem, BuildError> {
        Ok(DeleteProductSuccessResponseProductsItem {
            action: self.action,
            result: self.result,
            product: self.product,
        })
    }
}
