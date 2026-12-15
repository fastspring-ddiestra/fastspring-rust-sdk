pub use crate::prelude::*;

/// A custom key-value pair for tagging.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteTagsItem {
    /// The tag key or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The tag value associated with this key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl QuoteTagsItem {
    pub fn builder() -> QuoteTagsItemBuilder {
        <QuoteTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteTagsItemBuilder {
    key: Option<String>,
    value: Option<String>,
}

impl QuoteTagsItemBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteTagsItem`].
    pub fn build(self) -> Result<QuoteTagsItem, BuildError> {
        Ok(QuoteTagsItem {
            key: self.key,
            value: self.value,
        })
    }
}
