pub use crate::prelude::*;

/// Proposed plan details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaInvoiceResponseItemsProposedPlan {
    /// Display name of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Product code of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Billing frequency of the proposed plan.
    #[serde(rename = "billingFrequency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_frequency: Option<String>,
    /// Price of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Price display of the proposed plan.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Discount on the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Discount display on the proposed plan.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// List of discounts applied to the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discounts: Option<Vec<DiscountAddOn>>,
    /// Quantity of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Subtotal amount of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Subtotal display amount of the proposed plan.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Tax amount of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Tax display amount of the proposed plan.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Total amount of the proposed plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Total display amount of the proposed plan.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Tax percentage of the proposed plan.
    #[serde(rename = "taxPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_percent: Option<f64>,
    /// Tax percentage display of the proposed plan.
    #[serde(rename = "taxPercentDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_percent_display: Option<String>,
    /// Start date of the period in epoch milliseconds.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Start date of the period in human-readable format.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// Start date of the period in ISO 8601 format.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// End date of the period in epoch milliseconds.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// End date of the period in human-readable format.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// End date of the period in ISO 8601 format.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Number of utilized proration days.
    #[serde(rename = "prorationUtilizedDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_utilized_days: Option<i64>,
    /// Number of remaining proration days.
    #[serde(rename = "prorationRemainingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_remaining_days: Option<i64>,
    /// Total number of proration days.
    #[serde(rename = "prorationTotalDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_total_days: Option<i64>,
    /// Prorated item charge amount.
    #[serde(rename = "proratedItemCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_charge: Option<f64>,
    /// Prorated item charge display amount.
    #[serde(rename = "proratedItemChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_charge_display: Option<String>,
    /// Prorated item credit amount.
    #[serde(rename = "proratedItemCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit: Option<f64>,
    /// Prorated item credit display amount.
    #[serde(rename = "proratedItemCreditDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_credit_display: Option<String>,
    /// Prorated item subtotal amount.
    #[serde(rename = "proratedItemSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_subtotal: Option<f64>,
    /// Prorated item subtotal display amount.
    #[serde(rename = "proratedItemSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_subtotal_display: Option<String>,
    /// Prorated item tax amount.
    #[serde(rename = "proratedItemTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax: Option<f64>,
    /// Prorated item tax display amount.
    #[serde(rename = "proratedItemTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_tax_display: Option<String>,
    /// Prorated item total amount.
    #[serde(rename = "proratedItemTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total: Option<f64>,
    /// Prorated item total display amount.
    #[serde(rename = "proratedItemTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorated_item_total_display: Option<String>,
    /// List of add-ons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<ProformaInvoiceResponseItemsProposedPlanAddonsItem>>,
    /// Subtotal amount of the subscription.
    #[serde(rename = "subscriptionSubtotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_subtotal: Option<f64>,
    /// Subtotal display amount of the subscription.
    #[serde(rename = "subscriptionSubtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_subtotal_display: Option<String>,
    /// Tax amount of the subscription.
    #[serde(rename = "subscriptionTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_tax: Option<f64>,
    /// Tax display amount of the subscription.
    #[serde(rename = "subscriptionTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_tax_display: Option<String>,
    /// Total amount of the subscription.
    #[serde(rename = "subscriptionTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_total: Option<f64>,
    /// Total display amount of the subscription.
    #[serde(rename = "subscriptionTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_total_display: Option<String>,
    /// Prorated charge amount of the subscription.
    #[serde(rename = "subscriptionProratedCharge")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_prorated_charge: Option<f64>,
    /// Prorated charge display amount of the subscription.
    #[serde(rename = "subscriptionProratedChargeDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_prorated_charge_display: Option<String>,
    /// Prorated credit amount of the subscription.
    #[serde(rename = "subscriptionProratedCredit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subscription_prorated_credit: Option<f64>,
    /// Prorated credit display amount of the subscription.
    #[serde(rename = "subscriptionProratedCreditDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_prorated_credit_display: Option<String>,
}

impl ProformaInvoiceResponseItemsProposedPlan {
    pub fn builder() -> ProformaInvoiceResponseItemsProposedPlanBuilder {
        <ProformaInvoiceResponseItemsProposedPlanBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseItemsProposedPlanBuilder {
    display: Option<String>,
    product: Option<String>,
    billing_frequency: Option<String>,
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
    addons: Option<Vec<ProformaInvoiceResponseItemsProposedPlanAddonsItem>>,
    subscription_subtotal: Option<f64>,
    subscription_subtotal_display: Option<String>,
    subscription_tax: Option<f64>,
    subscription_tax_display: Option<String>,
    subscription_total: Option<f64>,
    subscription_total_display: Option<String>,
    subscription_prorated_charge: Option<f64>,
    subscription_prorated_charge_display: Option<String>,
    subscription_prorated_credit: Option<f64>,
    subscription_prorated_credit_display: Option<String>,
}

impl ProformaInvoiceResponseItemsProposedPlanBuilder {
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

    pub fn addons(
        mut self,
        value: Vec<ProformaInvoiceResponseItemsProposedPlanAddonsItem>,
    ) -> Self {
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

    pub fn subscription_prorated_charge(mut self, value: f64) -> Self {
        self.subscription_prorated_charge = Some(value);
        self
    }

    pub fn subscription_prorated_charge_display(mut self, value: impl Into<String>) -> Self {
        self.subscription_prorated_charge_display = Some(value.into());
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

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseItemsProposedPlan`].
    pub fn build(self) -> Result<ProformaInvoiceResponseItemsProposedPlan, BuildError> {
        Ok(ProformaInvoiceResponseItemsProposedPlan {
            display: self.display,
            product: self.product,
            billing_frequency: self.billing_frequency,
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
            subscription_prorated_charge: self.subscription_prorated_charge,
            subscription_prorated_charge_display: self.subscription_prorated_charge_display,
            subscription_prorated_credit: self.subscription_prorated_credit,
            subscription_prorated_credit_display: self.subscription_prorated_credit_display,
        })
    }
}
