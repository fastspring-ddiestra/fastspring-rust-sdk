pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateorupdateProductOffersRequestProductsItemOffersItem {
    /// The type of offer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CreateorupdateProductOffersRequestProductsItemOffersItemType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<CreateorupdateProductOffersRequestProductsItemOffersItemDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
}

impl CreateorupdateProductOffersRequestProductsItemOffersItem {
    pub fn builder() -> CreateorupdateProductOffersRequestProductsItemOffersItemBuilder {
        <CreateorupdateProductOffersRequestProductsItemOffersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateorupdateProductOffersRequestProductsItemOffersItemBuilder {
    r#type: Option<CreateorupdateProductOffersRequestProductsItemOffersItemType>,
    display: Option<CreateorupdateProductOffersRequestProductsItemOffersItemDisplay>,
    items: Option<Vec<String>>,
}

impl CreateorupdateProductOffersRequestProductsItemOffersItemBuilder {
    pub fn r#type(
        mut self,
        value: CreateorupdateProductOffersRequestProductsItemOffersItemType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn display(
        mut self,
        value: CreateorupdateProductOffersRequestProductsItemOffersItemDisplay,
    ) -> Self {
        self.display = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<String>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateorupdateProductOffersRequestProductsItemOffersItem`].
    pub fn build(
        self,
    ) -> Result<CreateorupdateProductOffersRequestProductsItemOffersItem, BuildError> {
        Ok(CreateorupdateProductOffersRequestProductsItemOffersItem {
            r#type: self.r#type,
            display: self.display,
            items: self.items,
        })
    }
}
