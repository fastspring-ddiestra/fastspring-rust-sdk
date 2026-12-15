pub use crate::prelude::*;

/// Customer contact details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaCreateInvoiceResponseContact {
    /// Customer email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Customer first name.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Customer phone number (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Customer company (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Customer address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ProformaCreateInvoiceResponseContactAddress>,
}

impl ProformaCreateInvoiceResponseContact {
    pub fn builder() -> ProformaCreateInvoiceResponseContactBuilder {
        <ProformaCreateInvoiceResponseContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseContactBuilder {
    email: Option<String>,
    first_name: Option<String>,
    phone: Option<String>,
    company: Option<String>,
    address: Option<ProformaCreateInvoiceResponseContactAddress>,
}

impl ProformaCreateInvoiceResponseContactBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn address(mut self, value: ProformaCreateInvoiceResponseContactAddress) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseContact`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseContact, BuildError> {
        Ok(ProformaCreateInvoiceResponseContact {
            email: self.email,
            first_name: self.first_name,
            phone: self.phone,
            company: self.company,
            address: self.address,
        })
    }
}
