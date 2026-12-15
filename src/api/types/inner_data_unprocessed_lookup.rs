pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InnerDataUnprocessedLookup {
    /// Lookup identifiers for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
}

impl InnerDataUnprocessedLookup {
    pub fn builder() -> InnerDataUnprocessedLookupBuilder {
        <InnerDataUnprocessedLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InnerDataUnprocessedLookupBuilder {
    global: Option<String>,
}

impl InnerDataUnprocessedLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InnerDataUnprocessedLookup`].
    pub fn build(self) -> Result<InnerDataUnprocessedLookup, BuildError> {
        Ok(InnerDataUnprocessedLookup {
            global: self.global,
        })
    }
}
