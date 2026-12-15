pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma405ResponseError {
    /// Specific error message.
    #[serde(rename = "subscriptions.proforma.invoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_proforma_invoice: Option<String>,
}

impl Proforma405ResponseError {
    pub fn builder() -> Proforma405ResponseErrorBuilder {
        <Proforma405ResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma405ResponseErrorBuilder {
    subscriptions_proforma_invoice: Option<String>,
}

impl Proforma405ResponseErrorBuilder {
    pub fn subscriptions_proforma_invoice(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_proforma_invoice = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Proforma405ResponseError`].
    pub fn build(self) -> Result<Proforma405ResponseError, BuildError> {
        Ok(Proforma405ResponseError {
            subscriptions_proforma_invoice: self.subscriptions_proforma_invoice,
        })
    }
}
