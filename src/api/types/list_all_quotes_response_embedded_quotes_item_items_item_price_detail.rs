pub use crate::prelude::*;

/// Detailed breakdown of the item's pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail {
    /// Identifier or path for this item's pricing context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Quantity used for this price detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Array of plan objects associated with pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plans: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailBuilder {
    path: Option<String>,
    quantity: Option<i64>,
    plans: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn plans(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem>,
    ) -> Self {
        self.plans = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail, BuildError> {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetail {
                path: self.path,
                quantity: self.quantity,
                plans: self.plans,
            },
        )
    }
}
