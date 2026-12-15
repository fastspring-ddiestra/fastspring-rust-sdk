pub use crate::prelude::*;

/// Fulfillment details for the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderItemsItemFulfillments {
    /// Fulfillment instructions for the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemFulfillments {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderItemsItemFulfillmentsBuilder {
        <SubscriptionEntriesResponseItemOrderItemsItemFulfillmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderItemsItemFulfillmentsBuilder {
    instructions: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemFulfillmentsBuilder {
    pub fn instructions(mut self, value: impl Into<String>) -> Self {
        self.instructions = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderItemsItemFulfillments`].
    pub fn build(
        self,
    ) -> Result<SubscriptionEntriesResponseItemOrderItemsItemFulfillments, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderItemsItemFulfillments {
            instructions: self.instructions,
        })
    }
}
