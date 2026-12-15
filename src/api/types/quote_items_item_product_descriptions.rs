pub use crate::prelude::*;

/// Localized display and summary of the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteItemsItemProductDescriptions {
    /// Localized display text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<QuoteItemsItemProductDescriptionsDisplay>,
    /// Localized summary text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<QuoteItemsItemProductDescriptionsSummary>,
}

impl QuoteItemsItemProductDescriptions {
    pub fn builder() -> QuoteItemsItemProductDescriptionsBuilder {
        <QuoteItemsItemProductDescriptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemProductDescriptionsBuilder {
    display: Option<QuoteItemsItemProductDescriptionsDisplay>,
    summary: Option<QuoteItemsItemProductDescriptionsSummary>,
}

impl QuoteItemsItemProductDescriptionsBuilder {
    pub fn display(mut self, value: QuoteItemsItemProductDescriptionsDisplay) -> Self {
        self.display = Some(value);
        self
    }

    pub fn summary(mut self, value: QuoteItemsItemProductDescriptionsSummary) -> Self {
        self.summary = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemProductDescriptions`].
    pub fn build(self) -> Result<QuoteItemsItemProductDescriptions, BuildError> {
        Ok(QuoteItemsItemProductDescriptions {
            display: self.display,
            summary: self.summary,
        })
    }
}
