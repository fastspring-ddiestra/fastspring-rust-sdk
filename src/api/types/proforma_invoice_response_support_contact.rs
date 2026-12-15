pub use crate::prelude::*;

/// Support contact details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaInvoiceResponseSupportContact {
    /// Name of the support contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Email address of the support contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Website of the support contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl ProformaInvoiceResponseSupportContact {
    pub fn builder() -> ProformaInvoiceResponseSupportContactBuilder {
        <ProformaInvoiceResponseSupportContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseSupportContactBuilder {
    name: Option<String>,
    email: Option<String>,
    url: Option<String>,
}

impl ProformaInvoiceResponseSupportContactBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseSupportContact`].
    pub fn build(self) -> Result<ProformaInvoiceResponseSupportContact, BuildError> {
        Ok(ProformaInvoiceResponseSupportContact {
            name: self.name,
            email: self.email,
            url: self.url,
        })
    }
}
