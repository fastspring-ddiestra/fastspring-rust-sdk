pub use crate::prelude::*;

/// Driver information for cross-sell or upsell features.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdItemsItemDriver {
    /// Type of driver, such as cross-sell or upsell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Path or route identifier for the driver.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl GetOrdersByIdItemsItemDriver {
    pub fn builder() -> GetOrdersByIdItemsItemDriverBuilder {
        <GetOrdersByIdItemsItemDriverBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdItemsItemDriverBuilder {
    r#type: Option<String>,
    path: Option<String>,
}

impl GetOrdersByIdItemsItemDriverBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdItemsItemDriver`].
    pub fn build(self) -> Result<GetOrdersByIdItemsItemDriver, BuildError> {
        Ok(GetOrdersByIdItemsItemDriver {
            r#type: self.r#type,
            path: self.path,
        })
    }
}
