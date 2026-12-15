pub use crate::prelude::*;

/// Localized display text.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay {
    pub fn builder(
    ) -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplayBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplayBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplayBuilder {
    en: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplayBuilder {
    pub fn en(mut self, value: impl Into<String>) -> Self {
        self.en = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay`].
    pub fn build(
        self,
    ) -> Result<
        ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay,
        BuildError,
    > {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemProductDescriptionsDisplay {
                en: self.en,
            },
        )
    }
}
