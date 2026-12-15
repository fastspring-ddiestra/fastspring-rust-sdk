pub use crate::prelude::*;

/// Billing address of the customer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionEntriesResponseItemOrderAddress {
    /// City of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State or region code.
    #[serde(rename = "regionCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_code: Option<String>,
    /// Display name of the state or region.
    #[serde(rename = "regionDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_display: Option<String>,
    /// Region name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Postal or ZIP code.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Country code in ISO 3166-1 alpha-2 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Display format of the complete address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderAddress {
    pub fn builder() -> SubscriptionEntriesResponseItemOrderAddressBuilder {
        <SubscriptionEntriesResponseItemOrderAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionEntriesResponseItemOrderAddressBuilder {
    city: Option<String>,
    region_code: Option<String>,
    region_display: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
    display: Option<String>,
}

impl SubscriptionEntriesResponseItemOrderAddressBuilder {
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

    /// Consumes the builder and constructs a [`SubscriptionEntriesResponseItemOrderAddress`].
    pub fn build(self) -> Result<SubscriptionEntriesResponseItemOrderAddress, BuildError> {
        Ok(SubscriptionEntriesResponseItemOrderAddress {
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
