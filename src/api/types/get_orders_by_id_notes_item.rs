pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdNotesItem {
    /// The note text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Email of the user who added the note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<String>,
}

impl GetOrdersByIdNotesItem {
    pub fn builder() -> GetOrdersByIdNotesItemBuilder {
        <GetOrdersByIdNotesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdNotesItemBuilder {
    note: Option<String>,
    creator: Option<String>,
}

impl GetOrdersByIdNotesItemBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn creator(mut self, value: impl Into<String>) -> Self {
        self.creator = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdNotesItem`].
    pub fn build(self) -> Result<GetOrdersByIdNotesItem, BuildError> {
        Ok(GetOrdersByIdNotesItem {
            note: self.note,
            creator: self.creator,
        })
    }
}
