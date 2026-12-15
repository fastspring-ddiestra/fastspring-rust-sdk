pub use crate::prelude::*;

/// Details of any errors encountered during the API call.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdErrorOrdersItemError {
    /// Error message indicating the specific issue with the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

impl GetOrdersByIdErrorOrdersItemError {
    pub fn builder() -> GetOrdersByIdErrorOrdersItemErrorBuilder {
        <GetOrdersByIdErrorOrdersItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdErrorOrdersItemErrorBuilder {
    order: Option<String>,
}

impl GetOrdersByIdErrorOrdersItemErrorBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdErrorOrdersItemError`].
    pub fn build(self) -> Result<GetOrdersByIdErrorOrdersItemError, BuildError> {
        Ok(GetOrdersByIdErrorOrdersItemError { order: self.order })
    }
}
