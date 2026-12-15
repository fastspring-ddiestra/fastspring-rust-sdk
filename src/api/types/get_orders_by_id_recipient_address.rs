pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetOrdersByIdRecipientAddress {
    /// City, district, suburb, town, or village.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Two-letter ISO code of the US state.
    #[serde(rename = "regionCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// State or region, formatted for display.
    #[serde(rename = "regionDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_display: Option<String>,
    /// State or region.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// ZIP or postal code.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Two-letter country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// String of address information formatted for display.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

impl GetOrdersByIdRecipientAddress {
    pub fn builder() -> GetOrdersByIdRecipientAddressBuilder {
        <GetOrdersByIdRecipientAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetOrdersByIdRecipientAddressBuilder {
    city: Option<String>,
    region_code: Option<String>,
    region_display: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
    display: Option<String>,
}

impl GetOrdersByIdRecipientAddressBuilder {
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn region_code(mut self, value: impl Into<String>) -> Self {
        self.region_code = Some(value.into());
        self
    }

    pub fn region_display(mut self, value: impl Into<String>) -> Self {
        self.region_display = Some(value.into());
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

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetOrdersByIdRecipientAddress`].
    pub fn build(self) -> Result<GetOrdersByIdRecipientAddress, BuildError> {
        Ok(GetOrdersByIdRecipientAddress {
            city: self.city,
            region_code: self.region_code,
            region_display: self.region_display,
            region: self.region,
            postal_code: self.postal_code,
            country: self.country,
            display: self.display,
        })
    }
}
