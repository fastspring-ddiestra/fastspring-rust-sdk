pub use crate::prelude::*;

/// Key-value pair for tags.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateQuoteRequestTagsItem {
    /// The tag key or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The tag value associated with this key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl CreateQuoteRequestTagsItem {
    pub fn builder() -> CreateQuoteRequestTagsItemBuilder {
        <CreateQuoteRequestTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateQuoteRequestTagsItemBuilder {
    key: Option<String>,
    value: Option<String>,
}

impl CreateQuoteRequestTagsItemBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateQuoteRequestTagsItem`].
    pub fn build(self) -> Result<CreateQuoteRequestTagsItem, BuildError> {
        Ok(CreateQuoteRequestTagsItem {
            key: self.key,
            value: self.value,
        })
    }
}
