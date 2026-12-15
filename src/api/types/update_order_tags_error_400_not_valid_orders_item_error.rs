pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsError400NotValidOrdersItemError {
    /// A message describing the error.
    #[serde(rename = "items.product-path")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items_product_path: Option<String>,
}

impl UpdateOrderTagsError400NotValidOrdersItemError {
    pub fn builder() -> UpdateOrderTagsError400NotValidOrdersItemErrorBuilder {
        <UpdateOrderTagsError400NotValidOrdersItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsError400NotValidOrdersItemErrorBuilder {
    items_product_path: Option<String>,
}

impl UpdateOrderTagsError400NotValidOrdersItemErrorBuilder {
    pub fn items_product_path(mut self, value: impl Into<String>) -> Self {
        self.items_product_path = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsError400NotValidOrdersItemError`].
    pub fn build(self) -> Result<UpdateOrderTagsError400NotValidOrdersItemError, BuildError> {
        Ok(UpdateOrderTagsError400NotValidOrdersItemError {
            items_product_path: self.items_product_path,
        })
    }
}
