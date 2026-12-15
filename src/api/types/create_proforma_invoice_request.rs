pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateProformaInvoiceRequest {
    /// Unique identifier for the subscription.
    #[serde(default)]
    pub subscription: String,
    /// The product identifier.
    #[serde(default)]
    pub product: String,
    /// Indicates whether the invoice should account for proration.
    ///
    /// If you set prorate to `false`, FastSpring generates a proforma invoice that reflects changes that will take effect at the next renewal date.
    ///
    /// If you set prorate to `true`, FastSpring generates a proforma invoice that reflects changes that will take effect immediately.
    ///
    /// Note: Prorated invoices are only valid for one day, as the amount adjusts daily based on the remaining time until the next renewal.
    #[serde(default)]
    pub prorate: bool,
    /// The new quantity for the subscription.
    #[serde(default)]
    pub quantity: i64,
    /// The language code for the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<CreateProformaInvoiceRequestLanguage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<CreateProformaInvoiceRequestPricing>,
}

impl CreateProformaInvoiceRequest {
    pub fn builder() -> CreateProformaInvoiceRequestBuilder {
        <CreateProformaInvoiceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateProformaInvoiceRequestBuilder {
    subscription: Option<String>,
    product: Option<String>,
    prorate: Option<bool>,
    quantity: Option<i64>,
    language: Option<CreateProformaInvoiceRequestLanguage>,
    pricing: Option<CreateProformaInvoiceRequestPricing>,
}

impl CreateProformaInvoiceRequestBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn prorate(mut self, value: bool) -> Self {
        self.prorate = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn language(mut self, value: CreateProformaInvoiceRequestLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn pricing(mut self, value: CreateProformaInvoiceRequestPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateProformaInvoiceRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscription`](CreateProformaInvoiceRequestBuilder::subscription)
    /// - [`product`](CreateProformaInvoiceRequestBuilder::product)
    /// - [`prorate`](CreateProformaInvoiceRequestBuilder::prorate)
    /// - [`quantity`](CreateProformaInvoiceRequestBuilder::quantity)
    pub fn build(self) -> Result<CreateProformaInvoiceRequest, BuildError> {
        Ok(CreateProformaInvoiceRequest {
            subscription: self
                .subscription
                .ok_or_else(|| BuildError::missing_field("subscription"))?,
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            prorate: self
                .prorate
                .ok_or_else(|| BuildError::missing_field("prorate"))?,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            language: self.language,
            pricing: self.pricing,
        })
    }
}
