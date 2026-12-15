pub use crate::prelude::*;

/// Details of a single item in the invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceItem {
    /// Unique identifier for the invoice item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// ID of the original transaction item.
    #[serde(rename = "acquisitionTransactionItemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_transaction_item_id: Option<String>,
    /// Display name of the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// ID of the parent invoice.
    #[serde(rename = "invoiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<String>,
    /// ID of the parent item, if this is a child item.
    #[serde(rename = "parentId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// Array of any child items (usually empty).
    #[serde(rename = "childItems")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_items: Option<Vec<String>>,
    /// Format of the product (e.g., DIGITAL, PHYSICAL).
    #[serde(rename = "productFormat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_format: Option<String>,
    /// Catalog identifier or path for the product.
    #[serde(rename = "productPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_path: Option<String>,
    /// Type of product (BASE, ADD-ON, etc).
    #[serde(rename = "productType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_type: Option<String>,
    /// Unit price of the item before tax.
    #[serde(rename = "listPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub list_price: Option<f64>,
    /// Free trial duration, if applicable.
    #[serde(rename = "freeTrialPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_trial_period: Option<String>,
    /// Subscription billing period (e.g., monthly).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// Number of billing periods.
    #[serde(rename = "periodCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_count: Option<i64>,
    /// Date when the billing period ends.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub period_end_date: Option<DateTime<FixedOffset>>,
    /// Price charged for this billing period.
    #[serde(rename = "periodPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub period_price: Option<f64>,
    /// Cost of shipping applied to this item.
    #[serde(rename = "shippingPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub shipping_price: Option<f64>,
    /// Item total before shipping and tax.
    #[serde(rename = "totalPreShippingPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_pre_shipping_price: Option<f64>,
    /// Taxes applied to this item.
    #[serde(rename = "itemTaxes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_taxes: Option<Vec<InvoiceItemItemTaxesItem>>,
    /// Whether this is a subscription item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<bool>,
    /// If this item auto-renews.
    #[serde(rename = "autoRenew")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renew: Option<bool>,
    /// Whether this item is exempt from tax.
    #[serde(rename = "taxExempt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exempt: Option<bool>,
    /// Quantity of the product purchased.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Position of this item relative to others.
    #[serde(rename = "siblingPosition")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_position: Option<i64>,
    /// Detailed description of the item.
    #[serde(rename = "extendedItemDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extended_item_description: Option<String>,
}

impl InvoiceItem {
    pub fn builder() -> InvoiceItemBuilder {
        <InvoiceItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceItemBuilder {
    id: Option<String>,
    acquisition_transaction_item_id: Option<String>,
    display: Option<String>,
    invoice_id: Option<String>,
    parent_id: Option<String>,
    child_items: Option<Vec<String>>,
    product_format: Option<String>,
    product_path: Option<String>,
    product_type: Option<String>,
    list_price: Option<f64>,
    free_trial_period: Option<String>,
    period: Option<String>,
    period_count: Option<i64>,
    period_end_date: Option<DateTime<FixedOffset>>,
    period_price: Option<f64>,
    shipping_price: Option<f64>,
    total_pre_shipping_price: Option<f64>,
    item_taxes: Option<Vec<InvoiceItemItemTaxesItem>>,
    subscription: Option<bool>,
    auto_renew: Option<bool>,
    tax_exempt: Option<bool>,
    quantity: Option<i64>,
    sibling_position: Option<i64>,
    extended_item_description: Option<String>,
}

impl InvoiceItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn acquisition_transaction_item_id(mut self, value: impl Into<String>) -> Self {
        self.acquisition_transaction_item_id = Some(value.into());
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn invoice_id(mut self, value: impl Into<String>) -> Self {
        self.invoice_id = Some(value.into());
        self
    }

    pub fn parent_id(mut self, value: impl Into<String>) -> Self {
        self.parent_id = Some(value.into());
        self
    }

    pub fn child_items(mut self, value: Vec<String>) -> Self {
        self.child_items = Some(value);
        self
    }

    pub fn product_format(mut self, value: impl Into<String>) -> Self {
        self.product_format = Some(value.into());
        self
    }

    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn product_type(mut self, value: impl Into<String>) -> Self {
        self.product_type = Some(value.into());
        self
    }

    pub fn list_price(mut self, value: f64) -> Self {
        self.list_price = Some(value);
        self
    }

    pub fn free_trial_period(mut self, value: impl Into<String>) -> Self {
        self.free_trial_period = Some(value.into());
        self
    }

    pub fn period(mut self, value: impl Into<String>) -> Self {
        self.period = Some(value.into());
        self
    }

    pub fn period_count(mut self, value: i64) -> Self {
        self.period_count = Some(value);
        self
    }

    pub fn period_end_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.period_end_date = Some(value);
        self
    }

    pub fn period_price(mut self, value: f64) -> Self {
        self.period_price = Some(value);
        self
    }

    pub fn shipping_price(mut self, value: f64) -> Self {
        self.shipping_price = Some(value);
        self
    }

    pub fn total_pre_shipping_price(mut self, value: f64) -> Self {
        self.total_pre_shipping_price = Some(value);
        self
    }

    pub fn item_taxes(mut self, value: Vec<InvoiceItemItemTaxesItem>) -> Self {
        self.item_taxes = Some(value);
        self
    }

    pub fn subscription(mut self, value: bool) -> Self {
        self.subscription = Some(value);
        self
    }

    pub fn auto_renew(mut self, value: bool) -> Self {
        self.auto_renew = Some(value);
        self
    }

    pub fn tax_exempt(mut self, value: bool) -> Self {
        self.tax_exempt = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn sibling_position(mut self, value: i64) -> Self {
        self.sibling_position = Some(value);
        self
    }

    pub fn extended_item_description(mut self, value: impl Into<String>) -> Self {
        self.extended_item_description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InvoiceItem`].
    pub fn build(self) -> Result<InvoiceItem, BuildError> {
        Ok(InvoiceItem {
            id: self.id,
            acquisition_transaction_item_id: self.acquisition_transaction_item_id,
            display: self.display,
            invoice_id: self.invoice_id,
            parent_id: self.parent_id,
            child_items: self.child_items,
            product_format: self.product_format,
            product_path: self.product_path,
            product_type: self.product_type,
            list_price: self.list_price,
            free_trial_period: self.free_trial_period,
            period: self.period,
            period_count: self.period_count,
            period_end_date: self.period_end_date,
            period_price: self.period_price,
            shipping_price: self.shipping_price,
            total_pre_shipping_price: self.total_pre_shipping_price,
            item_taxes: self.item_taxes,
            subscription: self.subscription,
            auto_renew: self.auto_renew,
            tax_exempt: self.tax_exempt,
            quantity: self.quantity,
            sibling_position: self.sibling_position,
            extended_item_description: self.extended_item_description,
        })
    }
}
