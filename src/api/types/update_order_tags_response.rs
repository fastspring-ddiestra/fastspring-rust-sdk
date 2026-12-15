pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<UpdateOrderTagsResponseOrdersItem>>,
}

impl UpdateOrderTagsResponse {
    pub fn builder() -> UpdateOrderTagsResponseBuilder {
        <UpdateOrderTagsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsResponseBuilder {
    orders: Option<Vec<UpdateOrderTagsResponseOrdersItem>>,
}

impl UpdateOrderTagsResponseBuilder {
    pub fn orders(mut self, value: Vec<UpdateOrderTagsResponseOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsResponse`].
    pub fn build(self) -> Result<UpdateOrderTagsResponse, BuildError> {
        Ok(UpdateOrderTagsResponse {
            orders: self.orders,
        })
    }
}
