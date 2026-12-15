pub use crate::prelude::*;

/// Address details associated with the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEventsResponseUnprocessedEventsItemDataAddress {
    /// Address line 1 (e.g., street, PO box, or company name).
    #[serde(rename = "addressLine1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1: Option<String>,
    /// Address line 2 (e.g., apartment, suite, unit, or building).
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line2: Option<String>,
    /// City, district, suburb, town, or village.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Two-letter country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// ZIP or postal code.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Region code (<a href="https://en.wikipedia.org/wiki/ISO_3166-2">ISO 3166-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Custom region if not in predefined regions.
    #[serde(rename = "regionCustom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_custom: Option<String>,
    /// Company or account name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemDataAddress {
    pub fn builder() -> GetEventsResponseUnprocessedEventsItemDataAddressBuilder {
        <GetEventsResponseUnprocessedEventsItemDataAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEventsResponseUnprocessedEventsItemDataAddressBuilder {
    address_line1: Option<String>,
    address_line2: Option<String>,
    city: Option<String>,
    country: Option<String>,
    postal_code: Option<String>,
    region: Option<String>,
    region_custom: Option<String>,
    company: Option<String>,
}

impl GetEventsResponseUnprocessedEventsItemDataAddressBuilder {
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

    pub fn region_custom(mut self, value: impl Into<String>) -> Self {
        self.region_custom = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEventsResponseUnprocessedEventsItemDataAddress`].
    pub fn build(self) -> Result<GetEventsResponseUnprocessedEventsItemDataAddress, BuildError> {
        Ok(GetEventsResponseUnprocessedEventsItemDataAddress {
            address_line1: self.address_line1,
            address_line2: self.address_line2,
            city: self.city,
            country: self.country,
            postal_code: self.postal_code,
            region: self.region,
            region_custom: self.region_custom,
            company: self.company,
        })
    }
}
