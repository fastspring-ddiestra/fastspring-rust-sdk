pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsRequestOrdersItemTags {
    /// The order tag to be added or updated.
    #[serde(rename = "TagKey1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_key1: Option<String>,
    /// The order tag to be added or updated.
    #[serde(rename = "TagKey2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_key2: Option<String>,
}

impl UpdateOrderTagsRequestOrdersItemTags {
    pub fn builder() -> UpdateOrderTagsRequestOrdersItemTagsBuilder {
        <UpdateOrderTagsRequestOrdersItemTagsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsRequestOrdersItemTagsBuilder {
    tag_key1: Option<String>,
    tag_key2: Option<String>,
}

impl UpdateOrderTagsRequestOrdersItemTagsBuilder {
    pub fn tag_key1(mut self, value: impl Into<String>) -> Self {
        self.tag_key1 = Some(value.into());
        self
    }

    pub fn tag_key2(mut self, value: impl Into<String>) -> Self {
        self.tag_key2 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsRequestOrdersItemTags`].
    pub fn build(self) -> Result<UpdateOrderTagsRequestOrdersItemTags, BuildError> {
        Ok(UpdateOrderTagsRequestOrdersItemTags {
            tag_key1: self.tag_key1,
            tag_key2: self.tag_key2,
        })
    }
}
