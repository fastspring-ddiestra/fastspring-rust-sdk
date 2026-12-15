pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma500ResponseError {
    /// Specific error message.
    #[serde(rename = "subscriptions.proforma.invoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions_proforma_invoice: Option<String>,
}

impl Proforma500ResponseError {
    pub fn builder() -> Proforma500ResponseErrorBuilder {
        <Proforma500ResponseErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma500ResponseErrorBuilder {
    subscriptions_proforma_invoice: Option<String>,
}

impl Proforma500ResponseErrorBuilder {
    pub fn subscriptions_proforma_invoice(mut self, value: impl Into<String>) -> Self {
        self.subscriptions_proforma_invoice = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Proforma500ResponseError`].
    pub fn build(self) -> Result<Proforma500ResponseError, BuildError> {
        Ok(Proforma500ResponseError {
            subscriptions_proforma_invoice: self.subscriptions_proforma_invoice,
        })
    }
}
