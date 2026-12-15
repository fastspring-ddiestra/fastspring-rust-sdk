pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountLookup {
    /// A global lookup key used to retrieve account details dynamically from a static string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
    /// A custom lookup key used to retrieve account details dynamically from a static string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<String>,
}

impl GetOneAccountLookup {
    pub fn builder() -> GetOneAccountLookupBuilder {
        <GetOneAccountLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountLookupBuilder {
    global: Option<String>,
    custom: Option<String>,
}

impl GetOneAccountLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    pub fn custom(mut self, value: impl Into<String>) -> Self {
        self.custom = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccountLookup`].
    pub fn build(self) -> Result<GetOneAccountLookup, BuildError> {
        Ok(GetOneAccountLookup {
            global: self.global,
            custom: self.custom,
        })
    }
}
