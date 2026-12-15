pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersRequestProductsItem {
    /// The unique identifier for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<CreateorupdateProductOffersRequestProductsItemOffersItem>>,
}

impl CreateorupdateProductOffersRequestProductsItem {
    pub fn builder() -> CreateorupdateProductOffersRequestProductsItemBuilder {
        <CreateorupdateProductOffersRequestProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersRequestProductsItemBuilder {
    product: Option<String>,
    offers: Option<Vec<CreateorupdateProductOffersRequestProductsItemOffersItem>>,
}

impl CreateorupdateProductOffersRequestProductsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn offers(
        mut self,
        value: Vec<CreateorupdateProductOffersRequestProductsItemOffersItem>,
    ) -> Self {
        self.offers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersRequestProductsItem`].
    pub fn build(self) -> Result<CreateorupdateProductOffersRequestProductsItem, BuildError> {
        Ok(CreateorupdateProductOffersRequestProductsItem {
            product: self.product,
            offers: self.offers,
        })
    }
}
