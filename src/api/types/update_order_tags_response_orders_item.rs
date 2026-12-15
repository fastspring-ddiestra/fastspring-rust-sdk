pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsResponseOrdersItem {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Indicates that the request has succeeded or failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// The unique order identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

impl UpdateOrderTagsResponseOrdersItem {
    pub fn builder() -> UpdateOrderTagsResponseOrdersItemBuilder {
        <UpdateOrderTagsResponseOrdersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsResponseOrdersItemBuilder {
    action: Option<String>,
    result: Option<String>,
    order: Option<String>,
}

impl UpdateOrderTagsResponseOrdersItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsResponseOrdersItem`].
    pub fn build(self) -> Result<UpdateOrderTagsResponseOrdersItem, BuildError> {
        Ok(UpdateOrderTagsResponseOrdersItem {
            action: self.action,
            result: self.result,
            order: self.order,
        })
    }
}
