pub use crate::prelude::*;

/// Organization associated with the contact.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoiceRequestContactsItemOrganization {
    /// Legal name of the organization.
    #[serde(rename = "organizationName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<String>,
    /// Type or classification of the organization.
    #[serde(rename = "organizationType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_type: Option<String>,
    /// Internal or external reference ID for the organization.
    #[serde(rename = "organizationReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_reference: Option<String>,
}

impl InvoiceRequestContactsItemOrganization {
    pub fn builder() -> InvoiceRequestContactsItemOrganizationBuilder {
        <InvoiceRequestContactsItemOrganizationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceRequestContactsItemOrganizationBuilder {
    organization_name: Option<String>,
    organization_type: Option<String>,
    organization_reference: Option<String>,
}

impl InvoiceRequestContactsItemOrganizationBuilder {
    pub fn organization_name(mut self, value: impl Into<String>) -> Self {
        self.organization_name = Some(value.into());
        self
    }

    pub fn organization_type(mut self, value: impl Into<String>) -> Self {
        self.organization_type = Some(value.into());
        self
    }

    pub fn organization_reference(mut self, value: impl Into<String>) -> Self {
        self.organization_reference = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceRequestContactsItemOrganization`].
    pub fn build(self) -> Result<InvoiceRequestContactsItemOrganization, BuildError> {
        Ok(InvoiceRequestContactsItemOrganization {
            organization_name: self.organization_name,
            organization_type: self.organization_type,
            organization_reference: self.organization_reference,
        })
    }
}
