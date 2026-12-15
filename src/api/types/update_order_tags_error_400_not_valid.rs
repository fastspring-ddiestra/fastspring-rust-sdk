pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsError400NotValid {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<UpdateOrderTagsError400NotValidOrdersItem>>,
}

impl UpdateOrderTagsError400NotValid {
    pub fn builder() -> UpdateOrderTagsError400NotValidBuilder {
        <UpdateOrderTagsError400NotValidBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsError400NotValidBuilder {
    orders: Option<Vec<UpdateOrderTagsError400NotValidOrdersItem>>,
}

impl UpdateOrderTagsError400NotValidBuilder {
    pub fn orders(mut self, value: Vec<UpdateOrderTagsError400NotValidOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsError400NotValid`].
    pub fn build(self) -> Result<UpdateOrderTagsError400NotValid, BuildError> {
        Ok(UpdateOrderTagsError400NotValid {
            orders: self.orders,
        })
    }
}
