pub use crate::prelude::*;

/// Snapshot of the pricing plan for estimation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PlanSnapshot {
    /// Display name of the product/plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Product path ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Frequency of the billing cycle.
    #[serde(rename = "billingFrequency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_frequency: Option<String>,
    /// Unit price of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Formatted unit price.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Discount amount applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Formatted discount amount.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Quantity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Subtotal before tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted subtotal.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Tax amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Formatted tax amount.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Total amount including tax.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Formatted total amount.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Tax percentage applied.
    #[serde(rename = "taxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_percent: Option<f64>,
    /// Formatted tax percentage.
    #[serde(rename = "taxPercentDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_percent_display: Option<String>,
    /// Timestamp of plan period start.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Display string for period start.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO8601 string for period start.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// Timestamp of plan period end.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Display string for period end.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// ISO8601 string for period end.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Number of days utilized in the proration.
    #[serde(rename = "prorationUtilizedDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_utilized_days: Option<i64>,
    /// Number of days remaining in the proration.
    #[serde(rename = "prorationRemainingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_remaining_days: Option<i64>,
    /// Total days in the proration period.
    #[serde(rename = "prorationTotalDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_total_days: Option<i64>,
    /// Charge amount for the prorated period.
    #[serde(rename = "proratedItemCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_charge: Option<f64>,
    /// Formatted prorated charge.
    #[serde(rename = "proratedItemChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_charge_display: Option<String>,
    /// Credit amount for the prorated period.
    #[serde(rename = "proratedItemCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_credit: Option<f64>,
    /// Formatted prorated credit.
    #[serde(rename = "proratedItemCreditDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_display: Option<String>,
    /// Subtotal of proration adjustments.
    #[serde(rename = "proratedItemSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_subtotal: Option<f64>,
    /// Formatted proration subtotal.
    #[serde(rename = "proratedItemSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_subtotal_display: Option<String>,
    /// Tax on the prorated amount.
    #[serde(rename = "proratedItemTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_tax: Option<f64>,
    /// Formatted proration tax.
    #[serde(rename = "proratedItemTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_display: Option<String>,
    /// Total prorated amount.
    #[serde(rename = "proratedItemTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_item_total: Option<f64>,
    /// Formatted total prorated amount.
    #[serde(rename = "proratedItemTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_display: Option<String>,
    /// List of add-ons included in the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<AddonSnapshot>>,
    /// Subscription subtotal.
    #[serde(rename = "subscriptionSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_subtotal: Option<f64>,
    /// Formatted subscription subtotal.
    #[serde(rename = "subscriptionSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_subtotal_display: Option<String>,
    /// Subscription tax.
    #[serde(rename = "subscriptionTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_tax: Option<f64>,
    /// Formatted subscription tax.
    #[serde(rename = "subscriptionTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_tax_display: Option<String>,
    /// Subscription total.
    #[serde(rename = "subscriptionTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_total: Option<f64>,
    /// Formatted subscription total.
    #[serde(rename = "subscriptionTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_total_display: Option<String>,
    /// Credit amount for subscription proration.
    #[serde(rename = "subscriptionProratedCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_prorated_credit: Option<f64>,
    /// Formatted credit amount.
    #[serde(rename = "subscriptionProratedCreditDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_prorated_credit_display: Option<String>,
    /// Charge amount for subscription proration.
    #[serde(rename = "subscriptionProratedCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_prorated_charge: Option<f64>,
    /// Formatted charge amount.
    #[serde(rename = "subscriptionProratedChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_prorated_charge_display: Option<String>,
}

impl PlanSnapshot {
    pub fn builder() -> PlanSnapshotBuilder {
        <PlanSnapshotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PlanSnapshotBuilder {
    display: Option<String>,
    product: Option<String>,
    billing_frequency: Option<String>,
    price: Option<f64>,
    price_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    quantity: Option<i64>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    tax: Option<f64>,
    tax_display: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    tax_percent: Option<f64>,
    tax_percent_display: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    proration_utilized_days: Option<i64>,
    proration_remaining_days: Option<i64>,
    proration_total_days: Option<i64>,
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
    addons: Option<Vec<AddonSnapshot>>,
    subscription_subtotal: Option<f64>,
    subscription_subtotal_display: Option<String>,
    subscription_tax: Option<f64>,
    subscription_tax_display: Option<String>,
    subscription_total: Option<f64>,
    subscription_total_display: Option<String>,
    subscription_prorated_credit: Option<f64>,
    subscription_prorated_credit_display: Option<String>,
    subscription_prorated_charge: Option<f64>,
    subscription_prorated_charge_display: Option<String>,
}

impl PlanSnapshotBuilder {
    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn billing_frequency(mut self, value: impl Into<String>) -> Self {
        self.billing_frequency = Some(value.into());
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

    pub fn period_start_date(mut self, value: i64) -> Self {
        self.period_start_date = Some(value);
        self
    }

    pub fn period_start_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display = Some(value.into());
        self
    }

    pub fn period_start_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_start_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn period_end_date(mut self, value: i64) -> Self {
        self.period_end_date = Some(value);
        self
    }

    pub fn period_end_date_display(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display = Some(value.into());
        self
    }

    pub fn period_end_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.period_end_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn proration_utilized_days(mut self, value: i64) -> Self {
        self.proration_utilized_days = Some(value);
        self
    }

    pub fn proration_remaining_days(mut self, value: i64) -> Self {
        self.proration_remaining_days = Some(value);
        self
    }

    pub fn proration_total_days(mut self, value: i64) -> Self {
        self.proration_total_days = Some(value);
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

    pub fn addons(mut self, value: Vec<AddonSnapshot>) -> Self {
        self.addons = Some(value);
        self
    }

    pub fn subscription_subtotal(mut self, value: f64) -> Self {
        self.subscription_subtotal = Some(value);
        self
    }

    pub fn subscription_subtotal_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_subtotal_display = Some(value.into());
        self
    }

    pub fn subscription_tax(mut self, value: f64) -> Self {
        self.subscription_tax = Some(value);
        self
    }

    pub fn subscription_tax_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_tax_display = Some(value.into());
        self
    }

    pub fn subscription_total(mut self, value: f64) -> Self {
        self.subscription_total = Some(value);
        self
    }

    pub fn subscription_total_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_total_display = Some(value.into());
        self
    }

    pub fn subscription_prorated_credit(mut self, value: f64) -> Self {
        self.subscription_prorated_credit = Some(value);
        self
    }

    pub fn subscription_prorated_credit_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_prorated_credit_display = Some(value.into());
        self
    }

    pub fn subscription_prorated_charge(mut self, value: f64) -> Self {
        self.subscription_prorated_charge = Some(value);
        self
    }

    pub fn subscription_prorated_charge_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_prorated_charge_display = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PlanSnapshot`].
    pub fn build(self) -> Result<PlanSnapshot, BuildError> {
        Ok(PlanSnapshot {
            display: self.display,
            product: self.product,
            billing_frequency: self.billing_frequency,
            price: self.price,
            price_display: self.price_display,
            discount: self.discount,
            discount_display: self.discount_display,
            quantity: self.quantity,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            tax: self.tax,
            tax_display: self.tax_display,
            total: self.total,
            total_display: self.total_display,
            tax_percent: self.tax_percent,
            tax_percent_display: self.tax_percent_display,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            proration_utilized_days: self.proration_utilized_days,
            proration_remaining_days: self.proration_remaining_days,
            proration_total_days: self.proration_total_days,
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
            addons: self.addons,
            subscription_subtotal: self.subscription_subtotal,
            subscription_subtotal_display: self.subscription_subtotal_display,
            subscription_tax: self.subscription_tax,
            subscription_tax_display: self.subscription_tax_display,
            subscription_total: self.subscription_total,
            subscription_total_display: self.subscription_total_display,
            subscription_prorated_credit: self.subscription_prorated_credit,
            subscription_prorated_credit_display: self.subscription_prorated_credit_display,
            subscription_prorated_charge: self.subscription_prorated_charge,
            subscription_prorated_charge_display: self.subscription_prorated_charge_display,
        })
    }
}
