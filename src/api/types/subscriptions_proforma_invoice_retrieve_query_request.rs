pub use crate::prelude::*;

/// Query parameters for retrieve
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubscriptionsProformaInvoiceRetrieveQueryRequest {
    /// Specify the language for the proforma invoice content. If not provided, defaults to the subscription's language or 'en'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<RetrieveProformaInvoiceRequestLang>,
}

impl SubscriptionsProformaInvoiceRetrieveQueryRequest {
    pub fn builder() -> SubscriptionsProformaInvoiceRetrieveQueryRequestBuilder {
        <SubscriptionsProformaInvoiceRetrieveQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionsProformaInvoiceRetrieveQueryRequestBuilder {
    lang: Option<RetrieveProformaInvoiceRequestLang>,
}

impl SubscriptionsProformaInvoiceRetrieveQueryRequestBuilder {
    pub fn lang(mut self, value: RetrieveProformaInvoiceRequestLang) -> Self {
        self.lang = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionsProformaInvoiceRetrieveQueryRequest`].
    pub fn build(self) -> Result<SubscriptionsProformaInvoiceRetrieveQueryRequest, BuildError> {
        Ok(SubscriptionsProformaInvoiceRetrieveQueryRequest { lang: self.lang })
    }
}
