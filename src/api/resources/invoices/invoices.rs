use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct InvoicesClient {
    pub http_client: HttpClient,
}

impl InvoicesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates and finalizes a new invoice with custom contacts, items, pricing, and optional payment configuration.
    ///
    /// This endpoint returns a detailed invoice object, including totals, payment URLs, and contact metadata, based on the request body provided.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .invoices
    ///         .create(
    ///             &InvoiceRequest {
    ///                 currency_code: "USD".to_string(),
    ///                 language_code: Some("en".to_string()),
    ///                 auto_convert_payment_currency: Some(true),
    ///                 contacts: vec![
    ///                     InvoiceRequestContactsItem {
    ///                         contact_type: InvoiceRequestContactsItemContactType::DeliverTo,
    ///                         contact: InvoiceRequestContact {
    ///                             email: "recipient@example.com".to_string(),
    ///                             first_name: "John".to_string(),
    ///                             last_name: "Smith".to_string(),
    ///                             phone_number: Some("+1 555 000-0001".to_string()),
    ///                             company_name: Some("Example Company".to_string()),
    ///                             website: Some("https://example.com".to_string()),
    ///                             ..Default::default()
    ///                         },
    ///                         address: Some(InvoiceRequestContactsItemAddress {
    ///                             address_line1: Some("123 Main Street".to_string()),
    ///                             address_line2: Some("Suite 100".to_string()),
    ///                             city: Some("Metropolis".to_string()),
    ///                             postal_code: Some("12345".to_string()),
    ///                             country: Some("US".to_string()),
    ///                             ..Default::default()
    ///                         }),
    ///                         organization: Some(InvoiceRequestContactsItemOrganization {
    ///                             organization_name: Some("Example Company".to_string()),
    ///                             organization_type: Some("S Corporation".to_string()),
    ///                             ..Default::default()
    ///                         }),
    ///                     },
    ///                     InvoiceRequestContactsItem {
    ///                         contact_type: InvoiceRequestContactsItemContactType::BillTo,
    ///                         contact: InvoiceRequestContact {
    ///                             email: "billing@example.com".to_string(),
    ///                             first_name: "Jane".to_string(),
    ///                             last_name: "Doe".to_string(),
    ///                             phone_number: Some("+1 555 000-0002".to_string()),
    ///                             company_name: Some("Sample Corp".to_string()),
    ///                             website: Some("https://samplecorp.example".to_string()),
    ///                             full_name: Some("Jane Doe".to_string()),
    ///                             ..Default::default()
    ///                         },
    ///                         address: Some(InvoiceRequestContactsItemAddress {
    ///                             address_line1: Some("456 Elm Street".to_string()),
    ///                             address_line2: Some("Building B".to_string()),
    ///                             city: Some("Gotham".to_string()),
    ///                             region: Some("CA".to_string()),
    ///                             postal_code: Some("90210".to_string()),
    ///                             country: Some("US".to_string()),
    ///                             ..Default::default()
    ///                         }),
    ///                         organization: Some(InvoiceRequestContactsItemOrganization {
    ///                             organization_name: Some("Sample Corp".to_string()),
    ///                             organization_type: Some("Corporation".to_string()),
    ///                             organization_reference: Some("REF-001".to_string()),
    ///                             ..Default::default()
    ///                         }),
    ///                     },
    ///                 ],
    ///                 due_date: Some(DateTime::parse_from_rfc3339("2026-12-01T00:00:00Z").unwrap()),
    ///                 invoice_note: Some("Sample invoice note for reference.".to_string()),
    ///                 invoice_items: vec![InvoiceRequestInvoiceItemsItem {
    ///                     product_path: "sample-product".to_string(),
    ///                     quantity: 4,
    ///                     sku: Some("SKU-123".to_string()),
    ///                     use_catalog_pricing: true,
    ///                     display: Some("Sample Product Display Name".to_string()),
    ///                     summary: Some("Short product summary here.".to_string()),
    ///                     extended_item_description: Some(
    ///                         "Extended product description with additional details.".to_string(),
    ///                     ),
    ///                     ..Default::default()
    ///                 }],
    ///                 payment_method: "CARD".to_string(),
    ///                 mode: InvoiceRequestMode::Test,
    ///                 tags_json: Some(
    ///                     "{\"costCenter\": \"CC-1042\", \"purchaseOrder\": \"PO-2026-Q2-0042\"}"
    ///                         .to_string(),
    ///                 ),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &InvoiceRequest,
        options: Option<RequestOptions>,
    ) -> Result<InvoicePostResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "invoices/paymentInvoice",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieves the full details of an invoice using its unique `invoiceId`.
    ///
    /// This endpoint returns all invoice metadata, contacts, items, organization info, and calculated financial totals including tax, discount, and shipping.
    ///
    /// # Arguments
    ///
    /// * `invoice_id` - The unique identifier of the invoice to retrieve.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use dfs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         username: Some("<username>".to_string()),
    ///         password: Some("<password>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = DFSClient::new(config).expect("Failed to build client");
    ///     client
    ///         .invoices
    ///         .retrieve(&"ABCD0EF1GHIJKLMNOPQRSTUVWXYZ".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        invoice_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<InvoiceGetResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("invoices/{}", invoice_id),
                None,
                None,
                options,
            )
            .await
    }
}
