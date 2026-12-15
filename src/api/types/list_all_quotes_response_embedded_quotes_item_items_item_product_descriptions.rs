pub use crate::prelude::*;

/// Localized display and summary of the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions {
    /// Localized display text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay>,
    /// Localized summary text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsBuilder {
    display: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay>,
    summary: Option<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsBuilder {
    pub fn display(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay,
    ) -> Self {
        self.display = Some(value);
        self
    }

    pub fn summary(
        mut self,
        value: ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsSummary,
    ) -> Self {
        self.summary = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions, BuildError>
    {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptions {
                display: self.display,
                summary: self.summary,
            },
        )
    }
}
