pub use crate::prelude::*;

/// Co-term data if applicable.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProformaCreateInvoiceResponseCoTerm {
    /// Account associated with the co-term.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// ID of the co-term group.
    #[serde(rename = "coTermGroupId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_group_id: Option<String>,
}

impl ProformaCreateInvoiceResponseCoTerm {
    pub fn builder() -> ProformaCreateInvoiceResponseCoTermBuilder {
        <ProformaCreateInvoiceResponseCoTermBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseCoTermBuilder {
    account: Option<String>,
    co_term_group_id: Option<String>,
}

impl ProformaCreateInvoiceResponseCoTermBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn co_term_group_id(mut self, value: impl Into<String>) -> Self {
        self.co_term_group_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseCoTerm`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseCoTerm, BuildError> {
        Ok(ProformaCreateInvoiceResponseCoTerm {
            account: self.account,
            co_term_group_id: self.co_term_group_id,
        })
    }
}
