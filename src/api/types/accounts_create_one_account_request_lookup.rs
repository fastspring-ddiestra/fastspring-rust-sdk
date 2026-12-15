pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOneAccountRequestLookup {
    /// A custom lookup key used to retrieve account details dynamically from a static string. The string length must be greater than or equal to 4.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
}

impl CreateOneAccountRequestLookup {
    pub fn builder() -> CreateOneAccountRequestLookupBuilder {
        <CreateOneAccountRequestLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOneAccountRequestLookupBuilder {
    custom: Option<String>,
}

impl CreateOneAccountRequestLookupBuilder {
    pub fn custom(mut self, value: impl Into<String>) -> Self {
        self.custom = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateOneAccountRequestLookup`].
    pub fn build(self) -> Result<CreateOneAccountRequestLookup, BuildError> {
        Ok(CreateOneAccountRequestLookup {
            custom: self.custom,
        })
    }
}
