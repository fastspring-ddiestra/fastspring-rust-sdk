pub use crate::prelude::*;

/// Address of the quote recipient.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateQuoteRequestRecipientAddress {
    /// First line of the address.
    #[serde(rename = "addressLine1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1: Option<String>,
    /// Second line of the address, if any.
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line2: Option<String>,
    /// City or municipality.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// 2-letter country code.
    #[serde(default)]
    pub country: String,
    /// Postal or ZIP code.
    #[serde(rename = "postalCode")]
    #[serde(default)]
    pub postal_code: String,
    /// State, province, or region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

impl UpdateQuoteRequestRecipientAddress {
    pub fn builder() -> UpdateQuoteRequestRecipientAddressBuilder {
        <UpdateQuoteRequestRecipientAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateQuoteRequestRecipientAddressBuilder {
    address_line1: Option<String>,
    address_line2: Option<String>,
    city: Option<String>,
    country: Option<String>,
    postal_code: Option<String>,
    region: Option<String>,
}

impl UpdateQuoteRequestRecipientAddressBuilder {
    pub fn address_line1(mut self, value: impl Into<String>) -> Self {
        self.address_line1 = Some(value.into());
        self
    }

    pub fn address_line2(mut self, value: impl Into<String>) -> Self {
        self.address_line2 = Some(value.into());
        self
    }

    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateQuoteRequestRecipientAddress`].
    /// This method will fail if any of the following fields are not set:
    /// - [`country`](UpdateQuoteRequestRecipientAddressBuilder::country)
    /// - [`postal_code`](UpdateQuoteRequestRecipientAddressBuilder::postal_code)
    pub fn build(self) -> Result<UpdateQuoteRequestRecipientAddress, BuildError> {
        Ok(UpdateQuoteRequestRecipientAddress {
            address_line1: self.address_line1,
            address_line2: self.address_line2,
            city: self.city,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            postal_code: self
                .postal_code
                .ok_or_else(|| BuildError::missing_field("postal_code"))?,
            region: self.region,
        })
    }
}
