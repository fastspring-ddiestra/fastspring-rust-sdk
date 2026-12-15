pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsRequest {
    #[serde(default)]
    pub orders: Vec<UpdateOrderTagsRequestOrdersItem>,
}

impl UpdateOrderTagsRequest {
    pub fn builder() -> UpdateOrderTagsRequestBuilder {
        <UpdateOrderTagsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsRequestBuilder {
    orders: Option<Vec<UpdateOrderTagsRequestOrdersItem>>,
}

impl UpdateOrderTagsRequestBuilder {
    pub fn orders(mut self, value: Vec<UpdateOrderTagsRequestOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`orders`](UpdateOrderTagsRequestBuilder::orders)
    pub fn build(self) -> Result<UpdateOrderTagsRequest, BuildError> {
        Ok(UpdateOrderTagsRequest {
            orders: self
                .orders
                .ok_or_else(|| BuildError::missing_field("orders"))?,
        })
    }
}
