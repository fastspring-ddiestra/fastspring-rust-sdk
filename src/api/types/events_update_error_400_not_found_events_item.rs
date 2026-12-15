pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EventsUpdateError400NotFoundEventsItem {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The unique order identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The result of the action (e.g., success or error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EventsUpdateError400NotFoundEventsItemError>,
}

impl EventsUpdateError400NotFoundEventsItem {
    pub fn builder() -> EventsUpdateError400NotFoundEventsItemBuilder {
        <EventsUpdateError400NotFoundEventsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventsUpdateError400NotFoundEventsItemBuilder {
    action: Option<String>,
    event: Option<String>,
    result: Option<String>,
    error: Option<EventsUpdateError400NotFoundEventsItemError>,
}

impl EventsUpdateError400NotFoundEventsItemBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: EventsUpdateError400NotFoundEventsItemError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventsUpdateError400NotFoundEventsItem`].
    pub fn build(self) -> Result<EventsUpdateError400NotFoundEventsItem, BuildError> {
        Ok(EventsUpdateError400NotFoundEventsItem {
            action: self.action,
            event: self.event,
            result: self.result,
            error: self.error,
        })
    }
}
