pub use crate::prelude::*;

/// Support contact details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaCreateInvoiceResponseSupportContact {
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

impl ProformaCreateInvoiceResponseSupportContact {
    pub fn builder() -> ProformaCreateInvoiceResponseSupportContactBuilder {
        <ProformaCreateInvoiceResponseSupportContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseSupportContactBuilder {
    name: Option<String>,
    email: Option<String>,
    url: Option<String>,
}

impl ProformaCreateInvoiceResponseSupportContactBuilder {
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

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseSupportContact`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseSupportContact, BuildError> {
        Ok(ProformaCreateInvoiceResponseSupportContact {
            name: self.name,
            email: self.email,
            url: self.url,
        })
    }
}
