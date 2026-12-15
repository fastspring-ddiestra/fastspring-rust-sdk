pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventsUpdateError400NotFoundEventsItemError {
    /// A message describing the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
}

impl EventsUpdateError400NotFoundEventsItemError {
    pub fn builder() -> EventsUpdateError400NotFoundEventsItemErrorBuilder {
        <EventsUpdateError400NotFoundEventsItemErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventsUpdateError400NotFoundEventsItemErrorBuilder {
    order: Option<String>,
}

impl EventsUpdateError400NotFoundEventsItemErrorBuilder {
    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EventsUpdateError400NotFoundEventsItemError`].
    pub fn build(self) -> Result<EventsUpdateError400NotFoundEventsItemError, BuildError> {
        Ok(EventsUpdateError400NotFoundEventsItemError { order: self.order })
    }
}
