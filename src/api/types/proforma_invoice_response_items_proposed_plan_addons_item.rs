pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaInvoiceResponseItemsProposedPlanAddonsItem {
    /// Display name of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Product code of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Price of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Price display of the add-on.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Discount on the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Discount display of the add-on.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// List of discounts applied to the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounts: Option<Vec<DiscountAddOn>>,
    /// Quantity of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Subtotal amount of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Subtotal display amount of the add-on.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Tax amount of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Tax display amount of the add-on.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Total amount of the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Total display amount of the add-on.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Tax percentage of the add-on.
    #[serde(rename = "taxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_percent: Option<f64>,
    /// Tax percentage display of the add-on.
    #[serde(rename = "taxPercentDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_percent_display: Option<String>,
    /// Prorated item charge amount.
    #[serde(rename = "proratedItemCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_charge: Option<f64>,
    /// Prorated item charge display amount.
    #[serde(rename = "proratedItemChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_charge_display: Option<String>,
    /// Prorated item credit amount.
    #[serde(rename = "proratedItemCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit: Option<f64>,
    /// Prorated item credit display amount.
    #[serde(rename = "proratedItemCreditDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_display: Option<String>,
    /// Prorated item subtotal amount.
    #[serde(rename = "proratedItemSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_subtotal: Option<f64>,
    /// Prorated item subtotal display amount.
    #[serde(rename = "proratedItemSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_subtotal_display: Option<String>,
    /// Prorated item tax amount.
    #[serde(rename = "proratedItemTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax: Option<f64>,
    /// Prorated item tax display amount.
    #[serde(rename = "proratedItemTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_display: Option<String>,
    /// Prorated item total amount.
    #[serde(rename = "proratedItemTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total: Option<f64>,
    /// Prorated item total display amount.
    #[serde(rename = "proratedItemTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_display: Option<String>,
}

impl ProformaInvoiceResponseItemsProposedPlanAddonsItem {
    pub fn builder() -> ProformaInvoiceResponseItemsProposedPlanAddonsItemBuilder {
        <ProformaInvoiceResponseItemsProposedPlanAddonsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseItemsProposedPlanAddonsItemBuilder {
    display: Option<String>,
    product: Option<String>,
    price: Option<f64>,
    price_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discounts: Option<Vec<DiscountAddOn>>,
    quantity: Option<i64>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    tax: Option<f64>,
    tax_display: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    tax_percent: Option<f64>,
    tax_percent_display: Option<String>,
    prorated_item_charge: Option<f64>,
    prorated_item_charge_display: Option<String>,
    prorated_item_credit: Option<f64>,
    prorated_item_credit_display: Option<String>,
    prorated_item_subtotal: Option<f64>,
    prorated_item_subtotal_display: Option<String>,
    prorated_item_tax: Option<f64>,
    prorated_item_tax_display: Option<String>,
    prorated_item_total: Option<f64>,
    prorated_item_total_display: Option<String>,
}

impl ProformaInvoiceResponseItemsProposedPlanAddonsItemBuilder {
    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn price_display(mut self, value: impl Into<String>) -> Self {
        self.price_display = Some(value.into());
        self
    }

    pub fn discount(mut self, value: f64) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn discount_display(mut self, value: impl Into<String>) -> Self {
        self.discount_display = Some(value.into());
        self
    }

    pub fn discounts(mut self, value: Vec<DiscountAddOn>) -> Self {
        self.discounts = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn subtotal(mut self, value: f64) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_display = Some(value.into());
        self
    }

    pub fn tax(mut self, value: f64) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn tax_display(mut self, value: impl Into<String>) -> Self {
        self.tax_display = Some(value.into());
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn total_display(mut self, value: impl Into<String>) -> Self {
        self.total_display = Some(value.into());
        self
    }

    pub fn tax_percent(mut self, value: f64) -> Self {
        self.tax_percent = Some(value);
        self
    }

    pub fn tax_percent_display(mut self, value: impl Into<String>) -> Self {
        self.tax_percent_display = Some(value.into());
        self
    }

    pub fn prorated_item_charge(mut self, value: f64) -> Self {
        self.prorated_item_charge = Some(value);
        self
    }

    pub fn prorated_item_charge_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_charge_display = Some(value.into());
        self
    }

    pub fn prorated_item_credit(mut self, value: f64) -> Self {
        self.prorated_item_credit = Some(value);
        self
    }

    pub fn prorated_item_credit_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_credit_display = Some(value.into());
        self
    }

    pub fn prorated_item_subtotal(mut self, value: f64) -> Self {
        self.prorated_item_subtotal = Some(value);
        self
    }

    pub fn prorated_item_subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_subtotal_display = Some(value.into());
        self
    }

    pub fn prorated_item_tax(mut self, value: f64) -> Self {
        self.prorated_item_tax = Some(value);
        self
    }

    pub fn prorated_item_tax_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_tax_display = Some(value.into());
        self
    }

    pub fn prorated_item_total(mut self, value: f64) -> Self {
        self.prorated_item_total = Some(value);
        self
    }

    pub fn prorated_item_total_display(mut self, value: impl Into<String>) -> Self {
        self.prorated_item_total_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseItemsProposedPlanAddonsItem`].
    pub fn build(self) -> Result<ProformaInvoiceResponseItemsProposedPlanAddonsItem, BuildError> {
        Ok(ProformaInvoiceResponseItemsProposedPlanAddonsItem {
            display: self.display,
            product: self.product,
            price: self.price,
            price_display: self.price_display,
            discount: self.discount,
            discount_display: self.discount_display,
            discounts: self.discounts,
            quantity: self.quantity,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            tax: self.tax,
            tax_display: self.tax_display,
            total: self.total,
            total_display: self.total_display,
            tax_percent: self.tax_percent,
            tax_percent_display: self.tax_percent_display,
            prorated_item_charge: self.prorated_item_charge,
            prorated_item_charge_display: self.prorated_item_charge_display,
            prorated_item_credit: self.prorated_item_credit,
            prorated_item_credit_display: self.prorated_item_credit_display,
            prorated_item_subtotal: self.prorated_item_subtotal,
            prorated_item_subtotal_display: self.prorated_item_subtotal_display,
            prorated_item_tax: self.prorated_item_tax,
            prorated_item_tax_display: self.prorated_item_tax_display,
            prorated_item_total: self.prorated_item_total,
            prorated_item_total_display: self.prorated_item_total_display,
        })
    }
}
