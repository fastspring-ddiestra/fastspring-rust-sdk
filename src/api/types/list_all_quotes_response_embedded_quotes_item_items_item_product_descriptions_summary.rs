pub use crate::prelude::*;

/// Localized summary text.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary {
    pub fn builder(
    ) -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummaryBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummaryBuilder {
    en: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummaryBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary`].
    pub fn build(
        self,
    ) -> Result<
        ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary,
        BuildError,
    > {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary {
                en: self.en,
            },
        )
    }
}
