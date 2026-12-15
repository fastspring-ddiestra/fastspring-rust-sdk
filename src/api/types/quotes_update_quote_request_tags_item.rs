pub use crate::prelude::*;

/// Key-value pair for tags.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateQuoteRequestTagsItem {
    /// The tag key or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The tag value associated with this key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl UpdateQuoteRequestTagsItem {
    pub fn builder() -> UpdateQuoteRequestTagsItemBuilder {
        <UpdateQuoteRequestTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateQuoteRequestTagsItemBuilder {
    key: Option<String>,
    value: Option<String>,
}

impl UpdateQuoteRequestTagsItemBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateQuoteRequestTagsItem`].
    pub fn build(self) -> Result<UpdateQuoteRequestTagsItem, BuildError> {
        Ok(UpdateQuoteRequestTagsItem {
            key: self.key,
            value: self.value,
        })
    }
}
