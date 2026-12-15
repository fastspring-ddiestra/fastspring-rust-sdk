pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOrderTagsRequestOrdersItemItemsItemAttributes {
    /// The attribute to be added or updated.
    #[serde(rename = "AttributeKey1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_key1: Option<String>,
    /// The attribute to be added or updated.
    #[serde(rename = "AttributeKey2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_key2: Option<String>,
}

impl UpdateOrderTagsRequestOrdersItemItemsItemAttributes {
    pub fn builder() -> UpdateOrderTagsRequestOrdersItemItemsItemAttributesBuilder {
        <UpdateOrderTagsRequestOrdersItemItemsItemAttributesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOrderTagsRequestOrdersItemItemsItemAttributesBuilder {
    attribute_key1: Option<String>,
    attribute_key2: Option<String>,
}

impl UpdateOrderTagsRequestOrdersItemItemsItemAttributesBuilder {
    pub fn attribute_key1(mut self, value: impl Into<String>) -> Self {
        self.attribute_key1 = Some(value.into());
        self
    }

    pub fn attribute_key2(mut self, value: impl Into<String>) -> Self {
        self.attribute_key2 = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOrderTagsRequestOrdersItemItemsItemAttributes`].
    pub fn build(self) -> Result<UpdateOrderTagsRequestOrdersItemItemsItemAttributes, BuildError> {
        Ok(UpdateOrderTagsRequestOrdersItemItemsItemAttributes {
            attribute_key1: self.attribute_key1,
            attribute_key2: self.attribute_key2,
        })
    }
}
