pub use crate::prelude::*;

/// Additional custom attributes for the product, represented as key-value pairs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateoneormorenewproductsRequestProductsItemAttributes {
    /// The color of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The storage capacity of the product (e.g., "256GB", "1TB").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemAttributes {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemAttributesBuilder {
        <CreateoneormorenewproductsRequestProductsItemAttributesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemAttributesBuilder {
    color: Option<String>,
    storage: Option<String>,
}

impl CreateoneormorenewproductsRequestProductsItemAttributesBuilder {
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    pub fn storage(mut self, value: impl Into<String>) -> Self {
        self.storage = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemAttributes`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemAttributes, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemAttributes {
            color: self.color,
            storage: self.storage,
        })
    }
}
