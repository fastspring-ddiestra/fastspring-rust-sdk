pub use crate::prelude::*;

/// Organization data associated with a contact.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Organization {
    /// Unique ID for the organization.
    #[serde(rename = "organizationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    /// Full legal name of the organization.
    #[serde(rename = "organizationName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_name: Option<String>,
    /// Type of business entity.
    #[serde(rename = "organizationType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_type: Option<String>,
    /// Optional reference code for this organization.
    #[serde(rename = "organizationReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_reference: Option<String>,
}

impl Organization {
    pub fn builder() -> OrganizationBuilder {
        <OrganizationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OrganizationBuilder {
    organization_id: Option<String>,
    organization_name: Option<String>,
    organization_type: Option<String>,
    organization_reference: Option<String>,
}

impl OrganizationBuilder {
    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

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

    /// Consumes the builder and constructs a [`Organization`].
    pub fn build(self) -> Result<Organization, BuildError> {
        Ok(Organization {
            organization_id: self.organization_id,
            organization_name: self.organization_name,
            organization_type: self.organization_type,
            organization_reference: self.organization_reference,
        })
    }
}
