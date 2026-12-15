pub use crate::prelude::*;

/// Detailed data associated with the event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseUnprocessedEventsItemData {
    /// Identifier associated with the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Account identifier for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Contact details for the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<GetEventsResponseUnprocessedEventsItemDataContact>,
    /// Address details associated with the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<GetEventsResponseUnprocessedEventsItemDataAddress>,
    /// Two-letter language code (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">ISO 639</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Two-letter country code (<a href="https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2">ISO 3166-1 alpha-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<GetEventsResponseUnprocessedEventsItemDataLookup>,
    /// FastSpring account URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemData {
    pub fn builder() -> GetEventsResponseUnprocessedEventsItemDataBuilder {
        <GetEventsResponseUnprocessedEventsItemDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseUnprocessedEventsItemDataBuilder {
    id: Option<String>,
    account: Option<String>,
    contact: Option<GetEventsResponseUnprocessedEventsItemDataContact>,
    address: Option<GetEventsResponseUnprocessedEventsItemDataAddress>,
    language: Option<String>,
    country: Option<String>,
    lookup: Option<GetEventsResponseUnprocessedEventsItemDataLookup>,
    url: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemDataBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn contact(mut self, value: GetEventsResponseUnprocessedEventsItemDataContact) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn address(mut self, value: GetEventsResponseUnprocessedEventsItemDataAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn lookup(mut self, value: GetEventsResponseUnprocessedEventsItemDataLookup) -> Self {
        self.lookup = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseUnprocessedEventsItemData`].
    pub fn build(self) -> Result<GetEventsResponseUnprocessedEventsItemData, BuildError> {
        Ok(GetEventsResponseUnprocessedEventsItemData {
            id: self.id,
            account: self.account,
            contact: self.contact,
            address: self.address,
            language: self.language,
            country: self.country,
            lookup: self.lookup,
            url: self.url,
        })
    }
}
