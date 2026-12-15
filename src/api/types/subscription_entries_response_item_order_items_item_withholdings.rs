pub use crate::prelude::*;

/// Withholding details for the item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderItemsItemWithholdings {
    /// Indicates if tax withholdings apply.
    #[serde(rename = "taxWithholdings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_withholdings: Option<bool>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemWithholdings {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderItemsItemWithholdingsBuilder {
        <SubscriptionEntriesResponseItemOrderItemsItemWithholdingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderItemsItemWithholdingsBuilder {
    tax_withholdings: Option<bool>,
}

impl SubscriptionEntriesResponseItemOrderItemsItemWithholdingsBuilder {
    pub fn tax_withholdings(mut self, value: bool) -> Self {
        self.tax_withholdings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderItemsItemWithholdings`].
    pub fn build(
        self,
    ) -> Result<SubscriptionEntriesResponseItemOrderItemsItemWithholdings, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderItemsItemWithholdings {
            tax_withholdings: self.tax_withholdings,
        })
    }
}
