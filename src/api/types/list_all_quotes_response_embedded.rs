pub use crate::prelude::*;

/// Embedded wrapper containing the quotes array.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbedded {
    /// Array of quote objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotes: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItem>>,
}

impl ListAllQuotesResponseEmbedded {
    pub fn builder() -> ListAllQuotesResponseEmbeddedBuilder {
        <ListAllQuotesResponseEmbeddedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedBuilder {
    quotes: Option<Vec<ListAllQuotesResponseEmbeddedQuotesItem>>,
}

impl ListAllQuotesResponseEmbeddedBuilder {
    pub fn quotes(mut self, value: Vec<ListAllQuotesResponseEmbeddedQuotesItem>) -> Self {
        self.quotes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbedded`].
    pub fn build(self) -> Result<ListAllQuotesResponseEmbedded, BuildError> {
        Ok(ListAllQuotesResponseEmbedded {
            quotes: self.quotes,
        })
    }
}
