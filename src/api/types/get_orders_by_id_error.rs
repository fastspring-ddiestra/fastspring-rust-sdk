pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdError {
    /// List of order responses from the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<GetOrdersByIdErrorOrdersItem>>,
}

impl GetOrdersByIdError {
    pub fn builder() -> GetOrdersByIdErrorBuilder {
        <GetOrdersByIdErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdErrorBuilder {
    orders: Option<Vec<GetOrdersByIdErrorOrdersItem>>,
}

impl GetOrdersByIdErrorBuilder {
    pub fn orders(mut self, value: Vec<GetOrdersByIdErrorOrdersItem>) -> Self {
        self.orders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdError`].
    pub fn build(self) -> Result<GetOrdersByIdError, BuildError> {
        Ok(GetOrdersByIdError {
            orders: self.orders,
        })
    }
}
