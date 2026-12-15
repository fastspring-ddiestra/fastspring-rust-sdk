pub use crate::prelude::*;

/// Summary of amounts due.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AmountDue {
    /// Subtotal of proration amounts.
    #[serde(rename = "prorationSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub proration_subtotal: Option<f64>,
    /// Formatted proration subtotal.
    #[serde(rename = "prorationSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_subtotal_display: Option<String>,
    /// Tax on proration amounts.
    #[serde(rename = "prorationTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub proration_tax: Option<f64>,
    /// Formatted proration tax.
    #[serde(rename = "prorationTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_tax_display: Option<String>,
    /// Total amount due now.
    #[serde(rename = "totalAmountDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_amount_due: Option<f64>,
    /// Formatted total amount due.
    #[serde(rename = "totalAmountDueDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_amount_due_display: Option<String>,
    /// Timestamp of the next charge.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
    /// Display string for next charge date.
    #[serde(rename = "nextChargeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display: Option<String>,
    /// ISO8601 string for next charge date.
    #[serde(rename = "nextChargeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display_iso8601: Option<String>,
    /// Amount of the next charge.
    #[serde(rename = "nextChargeAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_charge_amount: Option<f64>,
    /// Formatted amount of the next charge.
    #[serde(rename = "nextChargeAmountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_amount_display: Option<String>,
}

impl AmountDue {
    pub fn builder() -> AmountDueBuilder {
        <AmountDueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AmountDueBuilder {
    proration_subtotal: Option<f64>,
    proration_subtotal_display: Option<String>,
    proration_tax: Option<f64>,
    proration_tax_display: Option<String>,
    total_amount_due: Option<f64>,
    total_amount_due_display: Option<String>,
    next_charge_date: Option<i64>,
    next_charge_date_display: Option<String>,
    next_charge_date_display_iso8601: Option<String>,
    next_charge_amount: Option<f64>,
    next_charge_amount_display: Option<String>,
}

impl AmountDueBuilder {
    pub fn proration_subtotal(mut self, value: f64) -> Self {
        self.proration_subtotal = Some(value);
        self
    }

    pub fn proration_subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.proration_subtotal_display = Some(value.into());
        self
    }

    pub fn proration_tax(mut self, value: f64) -> Self {
        self.proration_tax = Some(value);
        self
    }

    pub fn proration_tax_display(mut self, value: impl Into<String>) -> Self {
        self.proration_tax_display = Some(value.into());
        self
    }

    pub fn total_amount_due(mut self, value: f64) -> Self {
        self.total_amount_due = Some(value);
        self
    }

    pub fn total_amount_due_display(mut self, value: impl Into<String>) -> Self {
        self.total_amount_due_display = Some(value.into());
        self
    }

    pub fn next_charge_date(mut self, value: i64) -> Self {
        self.next_charge_date = Some(value);
        self
    }

    pub fn next_charge_date_display(mut self, value: impl Into<String>) -> Self {
        self.next_charge_date_display = Some(value.into());
        self
    }

    pub fn next_charge_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.next_charge_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn next_charge_amount(mut self, value: f64) -> Self {
        self.next_charge_amount = Some(value);
        self
    }

    pub fn next_charge_amount_display(mut self, value: impl Into<String>) -> Self {
        self.next_charge_amount_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AmountDue`].
    pub fn build(self) -> Result<AmountDue, BuildError> {
        Ok(AmountDue {
            proration_subtotal: self.proration_subtotal,
            proration_subtotal_display: self.proration_subtotal_display,
            proration_tax: self.proration_tax,
            proration_tax_display: self.proration_tax_display,
            total_amount_due: self.total_amount_due,
            total_amount_due_display: self.total_amount_due_display,
            next_charge_date: self.next_charge_date,
            next_charge_date_display: self.next_charge_date_display,
            next_charge_date_display_iso8601: self.next_charge_date_display_iso8601,
            next_charge_amount: self.next_charge_amount,
            next_charge_amount_display: self.next_charge_amount_display,
        })
    }
}
