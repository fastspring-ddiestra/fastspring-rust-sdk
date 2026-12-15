pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseUnprocessedEventsItem {
    /// Identifier for the event in data array.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Indicates if this event has been processed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processed: Option<bool>,
    /// Creation timestamp of the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<EventType>,
    /// Indicates if the event occurred in a live environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Detailed data associated with the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<GetEventsResponseUnprocessedEventsItemData>,
    /// Unique identifier for the specific event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItem {
    pub fn builder() -> GetEventsResponseUnprocessedEventsItemBuilder {
        <GetEventsResponseUnprocessedEventsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseUnprocessedEventsItemBuilder {
    id: Option<String>,
    processed: Option<bool>,
    created: Option<i64>,
    r#type: Option<EventType>,
    live: Option<bool>,
    data: Option<GetEventsResponseUnprocessedEventsItemData>,
    event: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn processed(mut self, value: bool) -> Self {
        self.processed = Some(value);
        self
    }

    pub fn created(mut self, value: i64) -> Self {
        self.created = Some(value);
        self
    }

    pub fn r#type(mut self, value: EventType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }

    pub fn data(mut self, value: GetEventsResponseUnprocessedEventsItemData) -> Self {
        self.data = Some(value);
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseUnprocessedEventsItem`].
    pub fn build(self) -> Result<GetEventsResponseUnprocessedEventsItem, BuildError> {
        Ok(GetEventsResponseUnprocessedEventsItem {
            id: self.id,
            processed: self.processed,
            created: self.created,
            r#type: self.r#type,
            live: self.live,
            data: self.data,
            event: self.event,
        })
    }
}
