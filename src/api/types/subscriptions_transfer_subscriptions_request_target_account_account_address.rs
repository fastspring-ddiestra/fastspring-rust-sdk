pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSubscriptionsRequestTargetAccountAccountAddress {
    /// Address line 1 (e.g., street, PO box, or company name).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line1: Option<String>,
    /// City, district, or suburb for the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State, province, or region for the address. Some validations are applied for countries like USA, Canada, and Australia.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Country code for the address (<a href="https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2">two-letter country code - ISO 3166-1 alpha-2</a>).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Postal or ZIP code for the address.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
}

impl TransferSubscriptionsRequestTargetAccountAccountAddress {
    pub fn builder() -> TransferSubscriptionsRequestTargetAccountAccountAddressBuilder {
        <TransferSubscriptionsRequestTargetAccountAccountAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSubscriptionsRequestTargetAccountAccountAddressBuilder {
    line1: Option<String>,
    city: Option<String>,
    region: Option<String>,
    country: Option<String>,
    postal_code: Option<String>,
}

impl TransferSubscriptionsRequestTargetAccountAccountAddressBuilder {
    pub fn line1(mut self, value: impl Into<String>) -> Self {
        self.line1 = Some(value.into());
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

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransferSubscriptionsRequestTargetAccountAccountAddress`].
    pub fn build(
        self,
    ) -> Result<TransferSubscriptionsRequestTargetAccountAccountAddress, BuildError> {
        Ok(TransferSubscriptionsRequestTargetAccountAccountAddress {
            line1: self.line1,
            city: self.city,
            region: self.region,
            country: self.country,
            postal_code: self.postal_code,
        })
    }
}
