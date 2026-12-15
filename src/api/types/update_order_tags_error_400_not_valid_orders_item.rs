pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsError400NotValidOrdersItem {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique order identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// The outcome of the API request, indicating an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<UpdateOrderTagsError400NotValidOrdersItemError>,
}

impl UpdateOrderTagsError400NotValidOrdersItem {
    pub fn builder() -> UpdateOrderTagsError400NotValidOrdersItemBuilder {
        <UpdateOrderTagsError400NotValidOrdersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsError400NotValidOrdersItemBuilder {
    action: Option<String>,
    order: Option<String>,
    result: Option<String>,
    error: Option<UpdateOrderTagsError400NotValidOrdersItemError>,
}

impl UpdateOrderTagsError400NotValidOrdersItemBuilder {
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

    pub fn error(mut self, value: UpdateOrderTagsError400NotValidOrdersItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsError400NotValidOrdersItem`].
    pub fn build(self) -> Result<UpdateOrderTagsError400NotValidOrdersItem, BuildError> {
        Ok(UpdateOrderTagsError400NotValidOrdersItem {
            action: self.action,
            order: self.order,
            result: self.result,
            error: self.error,
        })
    }
}
