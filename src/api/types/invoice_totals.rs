pub use crate::prelude::*;

/// Final calculated totals for the invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InvoiceTotals {
    /// Formatted string showing final total.
    #[serde(rename = "payableTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payable_total_display: Option<String>,
    /// Formatted string showing subtotal.
    #[serde(rename = "subTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_total_display: Option<String>,
    /// Formatted string showing total discounts.
    #[serde(rename = "discountTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_total_display: Option<String>,
    /// Formatted string showing total tax.
    #[serde(rename = "taxTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_total_display: Option<String>,
    /// Formatted string showing shipping total.
    #[serde(rename = "shippingTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_total_display: Option<String>,
    /// Reason for tax exemption if applicable.
    #[serde(rename = "taxExemptionReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exemption_reason: Option<String>,
    /// Final amount due.
    #[serde(rename = "payableTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub payable_total: Option<f64>,
    /// Subtotal amount before taxes and discounts.
    #[serde(rename = "subTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub sub_total: Option<f64>,
    /// Total discounts applied.
    #[serde(rename = "discountTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_total: Option<f64>,
    /// Total tax amount.
    #[serde(rename = "taxTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_total: Option<f64>,
    /// Total fees added.
    #[serde(rename = "feesTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub fees_total: Option<f64>,
    /// Shipping cost.
    #[serde(rename = "shippingTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub shipping_total: Option<f64>,
    /// Income total from this invoice.
    #[serde(rename = "incomeTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub income_total: Option<f64>,
    /// Fees deducted before payout.
    #[serde(rename = "payoutFeesTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub payout_fees_total: Option<f64>,
    /// Taxes deducted before payout.
    #[serde(rename = "payoutTaxTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub payout_tax_total: Option<f64>,
    /// Final payout total.
    #[serde(rename = "payoutTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub payout_total: Option<f64>,
}

impl InvoiceTotals {
    pub fn builder() -> InvoiceTotalsBuilder {
        <InvoiceTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InvoiceTotalsBuilder {
    payable_total_display: Option<String>,
    sub_total_display: Option<String>,
    discount_total_display: Option<String>,
    tax_total_display: Option<String>,
    shipping_total_display: Option<String>,
    tax_exemption_reason: Option<String>,
    payable_total: Option<f64>,
    sub_total: Option<f64>,
    discount_total: Option<f64>,
    tax_total: Option<f64>,
    fees_total: Option<f64>,
    shipping_total: Option<f64>,
    income_total: Option<f64>,
    payout_fees_total: Option<f64>,
    payout_tax_total: Option<f64>,
    payout_total: Option<f64>,
}

impl InvoiceTotalsBuilder {
    pub fn payable_total_display(mut self, value: impl Into<String>) -> Self {
        self.payable_total_display = Some(value.into());
        self
    }

    pub fn sub_total_display(mut self, value: impl Into<String>) -> Self {
        self.sub_total_display = Some(value.into());
        self
    }

    pub fn discount_total_display(mut self, value: impl Into<String>) -> Self {
        self.discount_total_display = Some(value.into());
        self
    }

    pub fn tax_total_display(mut self, value: impl Into<String>) -> Self {
        self.tax_total_display = Some(value.into());
        self
    }

    pub fn shipping_total_display(mut self, value: impl Into<String>) -> Self {
        self.shipping_total_display = Some(value.into());
        self
    }

    pub fn tax_exemption_reason(mut self, value: impl Into<String>) -> Self {
        self.tax_exemption_reason = Some(value.into());
        self
    }

    pub fn payable_total(mut self, value: f64) -> Self {
        self.payable_total = Some(value);
        self
    }

    pub fn sub_total(mut self, value: f64) -> Self {
        self.sub_total = Some(value);
        self
    }

    pub fn discount_total(mut self, value: f64) -> Self {
        self.discount_total = Some(value);
        self
    }

    pub fn tax_total(mut self, value: f64) -> Self {
        self.tax_total = Some(value);
        self
    }

    pub fn fees_total(mut self, value: f64) -> Self {
        self.fees_total = Some(value);
        self
    }

    pub fn shipping_total(mut self, value: f64) -> Self {
        self.shipping_total = Some(value);
        self
    }

    pub fn income_total(mut self, value: f64) -> Self {
        self.income_total = Some(value);
        self
    }

    pub fn payout_fees_total(mut self, value: f64) -> Self {
        self.payout_fees_total = Some(value);
        self
    }

    pub fn payout_tax_total(mut self, value: f64) -> Self {
        self.payout_tax_total = Some(value);
        self
    }

    pub fn payout_total(mut self, value: f64) -> Self {
        self.payout_total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InvoiceTotals`].
    pub fn build(self) -> Result<InvoiceTotals, BuildError> {
        Ok(InvoiceTotals {
            payable_total_display: self.payable_total_display,
            sub_total_display: self.sub_total_display,
            discount_total_display: self.discount_total_display,
            tax_total_display: self.tax_total_display,
            shipping_total_display: self.shipping_total_display,
            tax_exemption_reason: self.tax_exemption_reason,
            payable_total: self.payable_total,
            sub_total: self.sub_total,
            discount_total: self.discount_total,
            tax_total: self.tax_total,
            fees_total: self.fees_total,
            shipping_total: self.shipping_total,
            income_total: self.income_total,
            payout_fees_total: self.payout_fees_total,
            payout_tax_total: self.payout_tax_total,
            payout_total: self.payout_total,
        })
    }
}
