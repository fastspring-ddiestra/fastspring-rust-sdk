pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InnerDataLookup {
    /// Lookup identifiers for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
}

impl InnerDataLookup {
    pub fn builder() -> InnerDataLookupBuilder {
        <InnerDataLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InnerDataLookupBuilder {
    global: Option<String>,
}

impl InnerDataLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InnerDataLookup`].
    pub fn build(self) -> Result<InnerDataLookup, BuildError> {
        Ok(InnerDataLookup {
            global: self.global,
        })
    }
}
