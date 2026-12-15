pub use crate::prelude::*;

/// Contact details used in invoice communication and processing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Contact {
    /// Unique ID for the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Email address of the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// First name of the contact.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name of the contact.
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Full name of the contact (if applicable).
    #[serde(rename = "fullName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Company name this contact represents.
    #[serde(rename = "companyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Contact's phone number.
    #[serde(rename = "phoneNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Website URL for the contact or company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Role of the contact in the invoice (e.g., SHIP-TO, BILL-TO, PAYMENT_FACILITATOR).
    #[serde(rename = "contactType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_type: Option<String>,
    /// Optional reference to an external service’s contact ID.
    #[serde(rename = "contactServiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_service_id: Option<String>,
    /// Optional reference to an external service’s organization ID.
    #[serde(rename = "contactOrganizationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_organization_id: Option<String>,
}

impl Contact {
    pub fn builder() -> ContactBuilder {
        <ContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContactBuilder {
    id: Option<String>,
    email: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    full_name: Option<String>,
    company_name: Option<String>,
    phone_number: Option<String>,
    website: Option<String>,
    contact_type: Option<String>,
    contact_service_id: Option<String>,
    contact_organization_id: Option<String>,
}

impl ContactBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn full_name(mut self, value: impl Into<String>) -> Self {
        self.full_name = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn contact_type(mut self, value: impl Into<String>) -> Self {
        self.contact_type = Some(value.into());
        self
    }

    pub fn contact_service_id(mut self, value: impl Into<String>) -> Self {
        self.contact_service_id = Some(value.into());
        self
    }

    pub fn contact_organization_id(mut self, value: impl Into<String>) -> Self {
        self.contact_organization_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Contact`].
    pub fn build(self) -> Result<Contact, BuildError> {
        Ok(Contact {
            id: self.id,
            email: self.email,
            first_name: self.first_name,
            last_name: self.last_name,
            full_name: self.full_name,
            company_name: self.company_name,
            phone_number: self.phone_number,
            website: self.website,
            contact_type: self.contact_type,
            contact_service_id: self.contact_service_id,
            contact_organization_id: self.contact_organization_id,
        })
    }
}
