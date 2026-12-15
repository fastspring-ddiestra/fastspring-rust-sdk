pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdErrorOrdersItem {
    /// The action performed by the API on the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Unique identifier for the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Details of any errors encountered during the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<GetOrdersByIdErrorOrdersItemError>,
}

impl GetOrdersByIdErrorOrdersItem {
    pub fn builder() -> GetOrdersByIdErrorOrdersItemBuilder {
        <GetOrdersByIdErrorOrdersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdErrorOrdersItemBuilder {
    action: Option<String>,
    order: Option<String>,
    result: Option<String>,
    error: Option<GetOrdersByIdErrorOrdersItemError>,
}

impl GetOrdersByIdErrorOrdersItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: GetOrdersByIdErrorOrdersItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdErrorOrdersItem`].
    pub fn build(self) -> Result<GetOrdersByIdErrorOrdersItem, BuildError> {
        Ok(GetOrdersByIdErrorOrdersItem {
            action: self.action,
            order: self.order,
            result: self.result,
            error: self.error,
        })
    }
}
