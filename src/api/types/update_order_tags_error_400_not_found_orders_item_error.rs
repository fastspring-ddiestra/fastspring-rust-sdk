pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsError400NotFoundOrdersItemError {
    /// A message describing the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

impl UpdateOrderTagsError400NotFoundOrdersItemError {
    pub fn builder() -> UpdateOrderTagsError400NotFoundOrdersItemErrorBuilder {
        <UpdateOrderTagsError400NotFoundOrdersItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsError400NotFoundOrdersItemErrorBuilder {
    order: Option<String>,
}

impl UpdateOrderTagsError400NotFoundOrdersItemErrorBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsError400NotFoundOrdersItemError`].
    pub fn build(self) -> Result<UpdateOrderTagsError400NotFoundOrdersItemError, BuildError> {
        Ok(UpdateOrderTagsError400NotFoundOrdersItemError { order: self.order })
    }
}
