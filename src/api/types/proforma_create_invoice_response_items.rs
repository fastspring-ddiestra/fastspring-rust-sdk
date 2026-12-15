pub use crate::prelude::*;

/// Details of the items in the proforma invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaCreateInvoiceResponseItems {
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The product identifier code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The new quantity for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Price details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<ProformaCreateInvoiceResponseItemsPrice>,
}

impl ProformaCreateInvoiceResponseItems {
    pub fn builder() -> ProformaCreateInvoiceResponseItemsBuilder {
        <ProformaCreateInvoiceResponseItemsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseItemsBuilder {
    subscription: Option<String>,
    product: Option<String>,
    quantity: Option<i64>,
    price: Option<ProformaCreateInvoiceResponseItemsPrice>,
}

impl ProformaCreateInvoiceResponseItemsBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn price(mut self, value: ProformaCreateInvoiceResponseItemsPrice) -> Self {
        self.price = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseItems`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseItems, BuildError> {
        Ok(ProformaCreateInvoiceResponseItems {
            subscription: self.subscription,
            product: self.product,
            quantity: self.quantity,
            price: self.price,
        })
    }
}
