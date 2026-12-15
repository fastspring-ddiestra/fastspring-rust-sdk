pub use crate::prelude::*;

/// Localized display text.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteItemsItemProductDescriptionsDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl QuoteItemsItemProductDescriptionsDisplay {
    pub fn builder() -> QuoteItemsItemProductDescriptionsDisplayBuilder {
        <QuoteItemsItemProductDescriptionsDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemProductDescriptionsDisplayBuilder {
    en: Option<String>,
}

impl QuoteItemsItemProductDescriptionsDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemProductDescriptionsDisplay`].
    pub fn build(self) -> Result<QuoteItemsItemProductDescriptionsDisplay, BuildError> {
        Ok(QuoteItemsItemProductDescriptionsDisplay { en: self.en })
    }
}
