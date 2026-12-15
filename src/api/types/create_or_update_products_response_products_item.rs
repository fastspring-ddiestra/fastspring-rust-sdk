pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOrUpdateProductsResponseProductsItem {
    /// The product identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The action performed on the product, `product.create` or `product.update`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique identifier of the product. Present when `action` is `product.create`.
    #[serde(rename = "created.id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_id: Option<String>,
    /// The unique identifier of the product. Present when `action` is `product.update`.
    #[serde(rename = "updated.id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_id: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl CreateOrUpdateProductsResponseProductsItem {
    pub fn builder() -> CreateOrUpdateProductsResponseProductsItemBuilder {
        <CreateOrUpdateProductsResponseProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOrUpdateProductsResponseProductsItemBuilder {
    product: Option<String>,
    action: Option<String>,
    created_id: Option<String>,
    updated_id: Option<String>,
    result: Option<String>,
}

impl CreateOrUpdateProductsResponseProductsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn created_id(mut self, value: impl Into<String>) -> Self {
        self.created_id = Some(value.into());
        self
    }

    pub fn updated_id(mut self, value: impl Into<String>) -> Self {
        self.updated_id = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateOrUpdateProductsResponseProductsItem`].
    pub fn build(self) -> Result<CreateOrUpdateProductsResponseProductsItem, BuildError> {
        Ok(CreateOrUpdateProductsResponseProductsItem {
            product: self.product,
            action: self.action,
            created_id: self.created_id,
            updated_id: self.updated_id,
            result: self.result,
        })
    }
}
