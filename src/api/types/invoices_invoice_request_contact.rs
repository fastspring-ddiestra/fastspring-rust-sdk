pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InvoiceRequestContact {
    /// Email address of the contact.
    #[serde(default)]
    pub email: String,
    /// First name of the contact.
    #[serde(rename = "firstName")]
    #[serde(default)]
    pub first_name: String,
    /// Last name of the contact.
    #[serde(rename = "lastName")]
    #[serde(default)]
    pub last_name: String,
    /// Contact phone number.
    #[serde(rename = "phoneNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Company name associated with the contact.
    #[serde(rename = "companyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Website URL associated with the contact or company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Optional full name if formatted manually.
    #[serde(rename = "fullName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}

impl InvoiceRequestContact {
    pub fn builder() -> InvoiceRequestContactBuilder {
        <InvoiceRequestContactBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceRequestContactBuilder {
    email: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    phone_number: Option<String>,
    company_name: Option<String>,
    website: Option<String>,
    full_name: Option<String>,
}

impl InvoiceRequestContactBuilder {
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

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn full_name(mut self, value: impl Into<String>) -> Self {
        self.full_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceRequestContact`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](InvoiceRequestContactBuilder::email)
    /// - [`first_name`](InvoiceRequestContactBuilder::first_name)
    /// - [`last_name`](InvoiceRequestContactBuilder::last_name)
    pub fn build(self) -> Result<InvoiceRequestContact, BuildError> {
        Ok(InvoiceRequestContact {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            first_name: self
                .first_name
                .ok_or_else(|| BuildError::missing_field("first_name"))?,
            last_name: self
                .last_name
                .ok_or_else(|| BuildError::missing_field("last_name"))?,
            phone_number: self.phone_number,
            company_name: self.company_name,
            website: self.website,
            full_name: self.full_name,
        })
    }
}
