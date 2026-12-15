pub use crate::prelude::*;

/// Customer address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaCreateInvoiceResponseContactAddress {
    /// Account ID of the customer.
    #[serde(rename = "accountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// First line of the address.
    #[serde(rename = "addressLine1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line1: Option<String>,
    /// City of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Region or state of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Postal code of the address.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Country of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

impl ProformaCreateInvoiceResponseContactAddress {
    pub fn builder() -> ProformaCreateInvoiceResponseContactAddressBuilder {
        <ProformaCreateInvoiceResponseContactAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseContactAddressBuilder {
    account_id: Option<String>,
    address_line1: Option<String>,
    city: Option<String>,
    region: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
}

impl ProformaCreateInvoiceResponseContactAddressBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn address_line1(mut self, value: impl Into<String>) -> Self {
        self.address_line1 = Some(value.into());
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

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseContactAddress`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseContactAddress, BuildError> {
        Ok(ProformaCreateInvoiceResponseContactAddress {
            account_id: self.account_id,
            address_line1: self.address_line1,
            city: self.city,
            region: self.region,
            postal_code: self.postal_code,
            country: self.country,
        })
    }
}
