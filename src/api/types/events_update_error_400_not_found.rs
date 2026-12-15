pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventsUpdateError400NotFound {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<EventsUpdateError400NotFoundEventsItem>>,
}

impl EventsUpdateError400NotFound {
    pub fn builder() -> EventsUpdateError400NotFoundBuilder {
        <EventsUpdateError400NotFoundBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventsUpdateError400NotFoundBuilder {
    events: Option<Vec<EventsUpdateError400NotFoundEventsItem>>,
}

impl EventsUpdateError400NotFoundBuilder {
    pub fn events(mut self, value: Vec<EventsUpdateError400NotFoundEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventsUpdateError400NotFound`].
    pub fn build(self) -> Result<EventsUpdateError400NotFound, BuildError> {
        Ok(EventsUpdateError400NotFound {
            events: self.events,
        })
    }
}
