pub use crate::prelude::*;

/// Account holder address information
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateOneAccountRequestAddress {
    #[serde(rename = "addressLine1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1: Option<String>,
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Region code, for example a US state (TX).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Free-text region, for countries without region codes.
    #[serde(rename = "regionCustom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_custom: Option<String>,
    /// Two-letter ISO country code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
}

impl UpdateOneAccountRequestAddress {
    pub fn builder() -> UpdateOneAccountRequestAddressBuilder {
        <UpdateOneAccountRequestAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateOneAccountRequestAddressBuilder {
    address_line1: Option<String>,
    address_line2: Option<String>,
    city: Option<String>,
    region: Option<String>,
    region_custom: Option<String>,
    country: Option<String>,
    postal_code: Option<String>,
}

impl UpdateOneAccountRequestAddressBuilder {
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

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateOneAccountRequestAddress`].
    pub fn build(self) -> Result<UpdateOneAccountRequestAddress, BuildError> {
        Ok(UpdateOneAccountRequestAddress {
            address_line1: self.address_line1,
            address_line2: self.address_line2,
            city: self.city,
            region: self.region,
            region_custom: self.region_custom,
            country: self.country,
            postal_code: self.postal_code,
        })
    }
}
