pub use crate::prelude::*;

/// Customer contact details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaInvoiceResponseContact {
    /// Email address of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// First name of the customer.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Phone number of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Company name of the customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Customer address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<ProformaInvoiceResponseContactAddress>,
}

impl ProformaInvoiceResponseContact {
    pub fn builder() -> ProformaInvoiceResponseContactBuilder {
        <ProformaInvoiceResponseContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseContactBuilder {
    email: Option<String>,
    first_name: Option<String>,
    phone: Option<String>,
    company: Option<String>,
    address: Option<ProformaInvoiceResponseContactAddress>,
}

impl ProformaInvoiceResponseContactBuilder {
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

    pub fn address(mut self, value: ProformaInvoiceResponseContactAddress) -> Self {
        self.address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseContact`].
    pub fn build(self) -> Result<ProformaInvoiceResponseContact, BuildError> {
        Ok(ProformaInvoiceResponseContact {
            email: self.email,
            first_name: self.first_name,
            phone: self.phone,
            company: self.company,
            address: self.address,
        })
    }
}
