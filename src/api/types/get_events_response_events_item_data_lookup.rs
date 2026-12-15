pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseEventsItemDataLookup {
    /// Lookup identifiers for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
}

impl GetEventsResponseEventsItemDataLookup {
    pub fn builder() -> GetEventsResponseEventsItemDataLookupBuilder {
        <GetEventsResponseEventsItemDataLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseEventsItemDataLookupBuilder {
    global: Option<String>,
}

impl GetEventsResponseEventsItemDataLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseEventsItemDataLookup`].
    pub fn build(self) -> Result<GetEventsResponseEventsItemDataLookup, BuildError> {
        Ok(GetEventsResponseEventsItemDataLookup {
            global: self.global,
        })
    }
}
