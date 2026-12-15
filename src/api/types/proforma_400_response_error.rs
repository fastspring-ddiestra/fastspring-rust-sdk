pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma400ResponseError {
    /// Specific error message.
    #[serde(rename = "subscriptions.proforma.invoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_proforma_invoice: Option<String>,
}

impl Proforma400ResponseError {
    pub fn builder() -> Proforma400ResponseErrorBuilder {
        <Proforma400ResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma400ResponseErrorBuilder {
    subscriptions_proforma_invoice: Option<String>,
}

impl Proforma400ResponseErrorBuilder {
    pub fn subscriptions_proforma_invoice(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_proforma_invoice = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Proforma400ResponseError`].
    pub fn build(self) -> Result<Proforma400ResponseError, BuildError> {
        Ok(Proforma400ResponseError {
            subscriptions_proforma_invoice: self.subscriptions_proforma_invoice,
        })
    }
}
