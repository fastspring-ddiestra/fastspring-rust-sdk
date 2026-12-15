pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetProductsByPthProductsItemOffersItem {
    /// A specific type of offer available for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<GetProductsByPthProductsItemOffersItemType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<GetProductsByPthProductsItemOffersItemDisplay>,
    /// List of product items included in the offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
}

impl GetProductsByPthProductsItemOffersItem {
    pub fn builder() -> GetProductsByPthProductsItemOffersItemBuilder {
        <GetProductsByPthProductsItemOffersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemOffersItemBuilder {
    r#type: Option<GetProductsByPthProductsItemOffersItemType>,
    display: Option<GetProductsByPthProductsItemOffersItemDisplay>,
    items: Option<Vec<String>>,
}

impl GetProductsByPthProductsItemOffersItemBuilder {
    pub fn r#type(mut self, value: GetProductsByPthProductsItemOffersItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn display(mut self, value: GetProductsByPthProductsItemOffersItemDisplay) -> Self {
        self.display = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<String>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemOffersItem`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemOffersItem, BuildError> {
        Ok(GetProductsByPthProductsItemOffersItem {
            r#type: self.r#type,
            display: self.display,
            items: self.items,
        })
    }
}
