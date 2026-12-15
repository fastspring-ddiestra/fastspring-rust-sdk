pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOneAccountAddress {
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
    /// Region code (<a href="https://en.wikipedia.org/wiki/ISO_3166-2">ISO 3166-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Custom region or state/province value when not covered by the standard region code.
    #[serde(rename = "regionCustom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_custom: Option<String>,
    /// ZIP or postal code.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Company or account name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
}

impl GetOneAccountAddress {
    pub fn builder() -> GetOneAccountAddressBuilder {
        <GetOneAccountAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOneAccountAddressBuilder {
    address_line1: Option<String>,
    address_line2: Option<String>,
    city: Option<String>,
    region: Option<String>,
    region_custom: Option<String>,
    postal_code: Option<String>,
    company: Option<String>,
}

impl GetOneAccountAddressBuilder {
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

    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    pub fn region_custom(mut self, value: impl Into<String>) -> Self {
        self.region_custom = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOneAccountAddress`].
    pub fn build(self) -> Result<GetOneAccountAddress, BuildError> {
        Ok(GetOneAccountAddress {
            address_line1: self.address_line1,
            address_line2: self.address_line2,
            city: self.city,
            region: self.region,
            region_custom: self.region_custom,
            postal_code: self.postal_code,
            company: self.company,
        })
    }
}
