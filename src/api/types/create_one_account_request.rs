pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateOneAccountRequest {
    #[serde(default)]
    pub contact: CreateOneAccountRequestContact,
    /// Two-letter language code (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">ISO 639</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Two-letter country code (<a href="https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2">ISO 3166-1 alpha-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<CreateOneAccountRequestLookup>,
}

impl CreateOneAccountRequest {
    pub fn builder() -> CreateOneAccountRequestBuilder {
        <CreateOneAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateOneAccountRequestBuilder {
    contact: Option<CreateOneAccountRequestContact>,
    language: Option<String>,
    country: Option<String>,
    lookup: Option<CreateOneAccountRequestLookup>,
}

impl CreateOneAccountRequestBuilder {
    pub fn contact(mut self, value: CreateOneAccountRequestContact) -> Self {
        self.contact = Some(value);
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

    pub fn lookup(mut self, value: CreateOneAccountRequestLookup) -> Self {
        self.lookup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateOneAccountRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contact`](CreateOneAccountRequestBuilder::contact)
    pub fn build(self) -> Result<CreateOneAccountRequest, BuildError> {
        Ok(CreateOneAccountRequest {
            contact: self
                .contact
                .ok_or_else(|| BuildError::missing_field("contact"))?,
            language: self.language,
            country: self.country,
            lookup: self.lookup,
        })
    }
}
