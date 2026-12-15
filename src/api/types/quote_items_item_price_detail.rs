pub use crate::prelude::*;

/// Detailed breakdown of the item's pricing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QuoteItemsItemPriceDetail {
    /// Identifier or path for this item's pricing context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Quantity used for this price detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Array of plan objects associated with pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plans: Option<Vec<QuoteItemsItemPriceDetailPlansItem>>,
}

impl QuoteItemsItemPriceDetail {
    pub fn builder() -> QuoteItemsItemPriceDetailBuilder {
        <QuoteItemsItemPriceDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemPriceDetailBuilder {
    path: Option<String>,
    quantity: Option<i64>,
    plans: Option<Vec<QuoteItemsItemPriceDetailPlansItem>>,
}

impl QuoteItemsItemPriceDetailBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn plans(mut self, value: Vec<QuoteItemsItemPriceDetailPlansItem>) -> Self {
        self.plans = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemPriceDetail`].
    pub fn build(self) -> Result<QuoteItemsItemPriceDetail, BuildError> {
        Ok(QuoteItemsItemPriceDetail {
            path: self.path,
            quantity: self.quantity,
            plans: self.plans,
        })
    }
}
