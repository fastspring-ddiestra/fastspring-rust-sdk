pub use crate::prelude::*;

/// Localized summary text.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteItemsItemProductDescriptionsSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl QuoteItemsItemProductDescriptionsSummary {
    pub fn builder() -> QuoteItemsItemProductDescriptionsSummaryBuilder {
        <QuoteItemsItemProductDescriptionsSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemProductDescriptionsSummaryBuilder {
    en: Option<String>,
}

impl QuoteItemsItemProductDescriptionsSummaryBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemProductDescriptionsSummary`].
    pub fn build(self) -> Result<QuoteItemsItemProductDescriptionsSummary, BuildError> {
        Ok(QuoteItemsItemProductDescriptionsSummary { en: self.en })
    }
}
