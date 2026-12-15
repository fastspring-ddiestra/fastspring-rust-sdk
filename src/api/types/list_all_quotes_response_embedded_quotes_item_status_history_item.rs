pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem {
    /// The status to which the quote was updated.
    #[serde(rename = "statusUpdatedTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_to: Option<String>,
    /// Full name of the person (or system) updating the status.
    #[serde(rename = "statusUpdatedByFullName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_by_full_name: Option<String>,
    /// Email of the user (or system) who updated the status.
    #[serde(rename = "statusUpdatedByEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_by_email: Option<String>,
    /// Timestamp of the status update.
    #[serde(rename = "statusUpdatedOn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub status_updated_on: Option<DateTime<FixedOffset>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItemBuilder {
        <ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItemBuilder {
    status_updated_to: Option<String>,
    status_updated_by_full_name: Option<String>,
    status_updated_by_email: Option<String>,
    status_updated_on: Option<DateTime<FixedOffset>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItemBuilder {
    pub fn status_updated_to(mut self, value: impl Into<String>) -> Self {
        self.status_updated_to = Some(value.into());
        self
    }

    pub fn status_updated_by_full_name(mut self, value: impl Into<String>) -> Self {
        self.status_updated_by_full_name = Some(value.into());
        self
    }

    pub fn status_updated_by_email(mut self, value: impl Into<String>) -> Self {
        self.status_updated_by_email = Some(value.into());
        self
    }

    pub fn status_updated_on(mut self, value: DateTime<FixedOffset>) -> Self {
        self.status_updated_on = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem, BuildError> {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemStatusHistoryItem {
            status_updated_to: self.status_updated_to,
            status_updated_by_full_name: self.status_updated_by_full_name,
            status_updated_by_email: self.status_updated_by_email,
            status_updated_on: self.status_updated_on,
        })
    }
}
