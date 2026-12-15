pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOneAccountRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<UpdateOneAccountRequestContact>,
    /// Two-letter language code (<a href="https://en.wikipedia.org/wiki/List_of_ISO_639_language_codes">ISO 639</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Two-letter country code (<a href="https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2">ISO 3166-1 alpha-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<UpdateOneAccountRequestLookup>,
    /// Account holder address information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<UpdateOneAccountRequestAddress>,
    /// Tax exemption information for the account
    #[serde(rename = "taxExemptionData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exemption_data: Option<String>,
}

impl UpdateOneAccountRequest {
    pub fn builder() -> UpdateOneAccountRequestBuilder {
        <UpdateOneAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOneAccountRequestBuilder {
    contact: Option<UpdateOneAccountRequestContact>,
    language: Option<String>,
    country: Option<String>,
    lookup: Option<UpdateOneAccountRequestLookup>,
    address: Option<UpdateOneAccountRequestAddress>,
    tax_exemption_data: Option<String>,
}

impl UpdateOneAccountRequestBuilder {
    pub fn contact(mut self, value: UpdateOneAccountRequestContact) -> Self {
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

    pub fn lookup(mut self, value: UpdateOneAccountRequestLookup) -> Self {
        self.lookup = Some(value);
        self
    }

    pub fn address(mut self, value: UpdateOneAccountRequestAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn tax_exemption_data(mut self, value: impl Into<String>) -> Self {
        self.tax_exemption_data = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOneAccountRequest`].
    pub fn build(self) -> Result<UpdateOneAccountRequest, BuildError> {
        Ok(UpdateOneAccountRequest {
            contact: self.contact,
            language: self.language,
            country: self.country,
            lookup: self.lookup,
            address: self.address,
            tax_exemption_data: self.tax_exemption_data,
        })
    }
}
