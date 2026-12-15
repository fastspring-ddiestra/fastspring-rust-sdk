pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOneAccountRequestLookup {
    /// A custom lookup key used to retrieve account details dynamically from a static string. The string length must be greater than or equal to 4.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
}

impl UpdateOneAccountRequestLookup {
    pub fn builder() -> UpdateOneAccountRequestLookupBuilder {
        <UpdateOneAccountRequestLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOneAccountRequestLookupBuilder {
    custom: Option<String>,
}

impl UpdateOneAccountRequestLookupBuilder {
    pub fn custom(mut self, value: impl Into<String>) -> Self {
        self.custom = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOneAccountRequestLookup`].
    pub fn build(self) -> Result<UpdateOneAccountRequestLookup, BuildError> {
        Ok(UpdateOneAccountRequestLookup {
            custom: self.custom,
        })
    }
}
