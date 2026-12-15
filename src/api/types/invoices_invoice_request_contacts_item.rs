pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InvoiceRequestContactsItem {
    /// Role of the contact in the invoice.
    #[serde(rename = "contactType")]
    pub contact_type: InvoiceRequestContactsItemContactType,
    #[serde(default)]
    pub contact: InvoiceRequestContact,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<InvoiceRequestContactsItemAddress>,
    /// Organization associated with the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization: Option<InvoiceRequestContactsItemOrganization>,
}

impl InvoiceRequestContactsItem {
    pub fn builder() -> InvoiceRequestContactsItemBuilder {
        <InvoiceRequestContactsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceRequestContactsItemBuilder {
    contact_type: Option<InvoiceRequestContactsItemContactType>,
    contact: Option<InvoiceRequestContact>,
    address: Option<InvoiceRequestContactsItemAddress>,
    organization: Option<InvoiceRequestContactsItemOrganization>,
}

impl InvoiceRequestContactsItemBuilder {
    pub fn contact_type(mut self, value: InvoiceRequestContactsItemContactType) -> Self {
        self.contact_type = Some(value);
        self
    }

    pub fn contact(mut self, value: InvoiceRequestContact) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn address(mut self, value: InvoiceRequestContactsItemAddress) -> Self {
        self.address = Some(value);
        self
    }

    pub fn organization(mut self, value: InvoiceRequestContactsItemOrganization) -> Self {
        self.organization = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoiceRequestContactsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`contact_type`](InvoiceRequestContactsItemBuilder::contact_type)
    /// - [`contact`](InvoiceRequestContactsItemBuilder::contact)
    pub fn build(self) -> Result<InvoiceRequestContactsItem, BuildError> {
        Ok(InvoiceRequestContactsItem {
            contact_type: self
                .contact_type
                .ok_or_else(|| BuildError::missing_field("contact_type"))?,
            contact: self
                .contact
                .ok_or_else(|| BuildError::missing_field("contact"))?,
            address: self.address,
            organization: self.organization,
        })
    }
}
