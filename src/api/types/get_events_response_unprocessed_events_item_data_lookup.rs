pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseUnprocessedEventsItemDataLookup {
    /// Lookup identifiers for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemDataLookup {
    pub fn builder() -> GetEventsResponseUnprocessedEventsItemDataLookupBuilder {
        <GetEventsResponseUnprocessedEventsItemDataLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseUnprocessedEventsItemDataLookupBuilder {
    global: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemDataLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseUnprocessedEventsItemDataLookup`].
    pub fn build(self) -> Result<GetEventsResponseUnprocessedEventsItemDataLookup, BuildError> {
        Ok(GetEventsResponseUnprocessedEventsItemDataLookup {
            global: self.global,
        })
    }
}
