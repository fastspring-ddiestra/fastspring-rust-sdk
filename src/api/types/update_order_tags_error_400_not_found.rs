pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsError400NotFound {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<UpdateOrderTagsError400NotFoundOrdersItem>>,
}

impl UpdateOrderTagsError400NotFound {
    pub fn builder() -> UpdateOrderTagsError400NotFoundBuilder {
        <UpdateOrderTagsError400NotFoundBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsError400NotFoundBuilder {
    orders: Option<Vec<UpdateOrderTagsError400NotFoundOrdersItem>>,
}

impl UpdateOrderTagsError400NotFoundBuilder {
    pub fn orders(mut self, value: Vec<UpdateOrderTagsError400NotFoundOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsError400NotFound`].
    pub fn build(self) -> Result<UpdateOrderTagsError400NotFound, BuildError> {
        Ok(UpdateOrderTagsError400NotFound {
            orders: self.orders,
        })
    }
}
