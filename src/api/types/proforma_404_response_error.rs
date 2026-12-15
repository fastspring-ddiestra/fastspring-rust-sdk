pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma404ResponseError {
    /// Specific error message.
    #[serde(rename = "subscriptions.proforma.invoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_proforma_invoice: Option<String>,
}

impl Proforma404ResponseError {
    pub fn builder() -> Proforma404ResponseErrorBuilder {
        <Proforma404ResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma404ResponseErrorBuilder {
    subscriptions_proforma_invoice: Option<String>,
}

impl Proforma404ResponseErrorBuilder {
    pub fn subscriptions_proforma_invoice(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_proforma_invoice = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Proforma404ResponseError`].
    pub fn build(self) -> Result<Proforma404ResponseError, BuildError> {
        Ok(Proforma404ResponseError {
            subscriptions_proforma_invoice: self.subscriptions_proforma_invoice,
        })
    }
}
