pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventsUpdateResponseDataLookup {
    /// Lookup identifiers for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<String>,
}

impl EventsUpdateResponseDataLookup {
    pub fn builder() -> EventsUpdateResponseDataLookupBuilder {
        <EventsUpdateResponseDataLookupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventsUpdateResponseDataLookupBuilder {
    global: Option<String>,
}

impl EventsUpdateResponseDataLookupBuilder {
    pub fn global(mut self, value: impl Into<String>) -> Self {
        self.global = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventsUpdateResponseDataLookup`].
    pub fn build(self) -> Result<EventsUpdateResponseDataLookup, BuildError> {
        Ok(EventsUpdateResponseDataLookup {
            global: self.global,
        })
    }
}
