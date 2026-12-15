pub use crate::prelude::*;

/// Details of the generated proforma invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaCreateInvoiceResponseInvoice {
    /// The invoice ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The product identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// The new quantity for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Total price of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_price: Option<ProformaCreateInvoiceResponseInvoiceTotalPrice>,
    /// Indicates if the invoice is prorated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated: Option<bool>,
    /// Language of the proforma invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Timestamp when the invoice was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
}

impl ProformaCreateInvoiceResponseInvoice {
    pub fn builder() -> ProformaCreateInvoiceResponseInvoiceBuilder {
        <ProformaCreateInvoiceResponseInvoiceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaCreateInvoiceResponseInvoiceBuilder {
    id: Option<String>,
    subscription: Option<String>,
    product: Option<String>,
    quantity: Option<i64>,
    total_price: Option<ProformaCreateInvoiceResponseInvoiceTotalPrice>,
    prorated: Option<bool>,
    language: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl ProformaCreateInvoiceResponseInvoiceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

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

    pub fn total_price(mut self, value: ProformaCreateInvoiceResponseInvoiceTotalPrice) -> Self {
        self.total_price = Some(value);
        self
    }

    pub fn prorated(mut self, value: bool) -> Self {
        self.prorated = Some(value);
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaCreateInvoiceResponseInvoice`].
    pub fn build(self) -> Result<ProformaCreateInvoiceResponseInvoice, BuildError> {
        Ok(ProformaCreateInvoiceResponseInvoice {
            id: self.id,
            subscription: self.subscription,
            product: self.product,
            quantity: self.quantity,
            total_price: self.total_price,
            prorated: self.prorated,
            language: self.language,
            created_at: self.created_at,
        })
    }
}
