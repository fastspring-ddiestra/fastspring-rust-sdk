pub use crate::prelude::*;

/// Address details used for invoice delivery and billing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Address {
    /// Unique identifier for the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Primary street address.
    #[serde(rename = "addressLine1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1: Option<String>,
    /// Secondary street address (e.g., suite or unit).
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line2: Option<String>,
    /// City or locality.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State, province, or region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Postal or ZIP code.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Country code in ISO 3166-1 alpha-2 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Custom region string if region is not standardized.
    #[serde(rename = "regionCustom")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_custom: Option<String>,
    /// Optional ID from an external address service.
    #[serde(rename = "addressServiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_service_id: Option<String>,
}

impl Address {
    pub fn builder() -> AddressBuilder {
        <AddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddressBuilder {
    id: Option<String>,
    address_line1: Option<String>,
    address_line2: Option<String>,
    city: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
    region_custom: Option<String>,
    address_service_id: Option<String>,
}

impl AddressBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn region_custom(mut self, value: impl Into<String>) -> Self {
        self.region_custom = Some(value.into());
        self
    }

    pub fn address_service_id(mut self, value: impl Into<String>) -> Self {
        self.address_service_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Address`].
    pub fn build(self) -> Result<Address, BuildError> {
        Ok(Address {
            id: self.id,
            address_line1: self.address_line1,
            address_line2: self.address_line2,
            city: self.city,
            region: self.region,
            postal_code: self.postal_code,
            country: self.country,
            region_custom: self.region_custom,
            address_service_id: self.address_service_id,
        })
    }
}
