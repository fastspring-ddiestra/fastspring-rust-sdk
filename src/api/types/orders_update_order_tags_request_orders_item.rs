pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsRequestOrdersItem {
    /// The order ID to be updated.
    #[serde(default)]
    pub order: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<UpdateOrderTagsRequestOrdersItemTags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<UpdateOrderTagsRequestOrdersItemItemsItem>>,
}

impl UpdateOrderTagsRequestOrdersItem {
    pub fn builder() -> UpdateOrderTagsRequestOrdersItemBuilder {
        <UpdateOrderTagsRequestOrdersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsRequestOrdersItemBuilder {
    order: Option<String>,
    tags: Option<UpdateOrderTagsRequestOrdersItemTags>,
    items: Option<Vec<UpdateOrderTagsRequestOrdersItemItemsItem>>,
}

impl UpdateOrderTagsRequestOrdersItemBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn tags(mut self, value: UpdateOrderTagsRequestOrdersItemTags) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<UpdateOrderTagsRequestOrdersItemItemsItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsRequestOrdersItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`order`](UpdateOrderTagsRequestOrdersItemBuilder::order)
    pub fn build(self) -> Result<UpdateOrderTagsRequestOrdersItem, BuildError> {
        Ok(UpdateOrderTagsRequestOrdersItem {
            order: self
                .order
                .ok_or_else(|| BuildError::missing_field("order"))?,
            tags: self.tags,
            items: self.items,
        })
    }
}
