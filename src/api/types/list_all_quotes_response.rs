pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponse {
    /// Embedded wrapper containing the quotes array.
    #[serde(rename = "_embedded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded: Option<ListAllQuotesResponseEmbedded>,
}

impl ListAllQuotesResponse {
    pub fn builder() -> ListAllQuotesResponseBuilder {
        <ListAllQuotesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseBuilder {
    embedded: Option<ListAllQuotesResponseEmbedded>,
}

impl ListAllQuotesResponseBuilder {
    pub fn embedded(mut self, value: ListAllQuotesResponseEmbedded) -> Self {
        self.embedded = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponse`].
    pub fn build(self) -> Result<ListAllQuotesResponse, BuildError> {
        Ok(ListAllQuotesResponse {
            embedded: self.embedded,
        })
    }
}
