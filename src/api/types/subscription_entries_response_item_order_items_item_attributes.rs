pub use crate::prelude::*;

/// Additional attributes of the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderItemsItemAttributes {
    /// Color of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Storage capacity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemAttributes {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderItemsItemAttributesBuilder {
        <SubscriptionEntriesResponseItemOrderItemsItemAttributesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderItemsItemAttributesBuilder {
    color: Option<String>,
    storage: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemAttributesBuilder {
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    pub fn storage(mut self, value: impl Into<String>) -> Self {
        self.storage = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderItemsItemAttributes`].
    pub fn build(
        self,
    ) -> Result<SubscriptionEntriesResponseItemOrderItemsItemAttributes, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderItemsItemAttributes {
            color: self.color,
            storage: self.storage,
        })
    }
}
