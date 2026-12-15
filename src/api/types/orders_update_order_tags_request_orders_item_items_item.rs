pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsRequestOrdersItemItemsItem {
    /// The product path of the product whose attributes will be added or updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<UpdateOrderTagsRequestOrdersItemItemsItemAttributes>,
}

impl UpdateOrderTagsRequestOrdersItemItemsItem {
    pub fn builder() -> UpdateOrderTagsRequestOrdersItemItemsItemBuilder {
        <UpdateOrderTagsRequestOrdersItemItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsRequestOrdersItemItemsItemBuilder {
    product: Option<String>,
    attributes: Option<UpdateOrderTagsRequestOrdersItemItemsItemAttributes>,
}

impl UpdateOrderTagsRequestOrdersItemItemsItemBuilder {
    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn attributes(
        mut self,
        value: UpdateOrderTagsRequestOrdersItemItemsItemAttributes,
    ) -> Self {
        self.attributes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsRequestOrdersItemItemsItem`].
    pub fn build(self) -> Result<UpdateOrderTagsRequestOrdersItemItemsItem, BuildError> {
        Ok(UpdateOrderTagsRequestOrdersItemItemsItem {
            product: self.product,
            attributes: self.attributes,
        })
    }
}
