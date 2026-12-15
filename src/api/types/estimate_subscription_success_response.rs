pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionSuccessResponse {
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// The subscription currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The timezone of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Start date of the current billing period in epoch milliseconds.
    #[serde(rename = "periodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date: Option<i64>,
    /// Human-readable format of the start date.
    #[serde(rename = "periodStartDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display: Option<String>,
    /// ISO 8601 format of the start date.
    #[serde(rename = "periodStartDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_start_date_display_iso8601: Option<String>,
    /// End date of the current billing period in epoch milliseconds.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Human-readable format of the end date.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// ISO 8601 format of the end date.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// Indicates whether this subscription change is eligible for proration.
    #[serde(rename = "isProratable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_proratable: Option<bool>,
    /// Indicates whether proration is available for this subscription change.
    /// When `Available`, the estimated charge or credit shown in this response
    /// will apply when you confirm the plan change. All other values indicate
    /// that proration cannot proceed and the reason why.
    ///
    /// Possible values:
    ///
    /// - `Available` — Proration is available.
    /// - `The subscription is inactive.` — The subscription must be active for proration to apply.
    /// - `The subscription is scheduled to be paused.` — Proration is not available while a pause is scheduled.
    /// - `The subscription is currently paused.` — Proration cannot be applied to a paused subscription.
    /// - `The subscription doesn't have a payment method on file.` — A payment method is required for proration.
    /// - `The payment method associated with the subscription can't be used for proration.` — The current payment method does not support proration.
    /// - `Subscriptions in the trial period are not eligible for proration.` — Trial subscriptions cannot be prorated.
    /// - `Subscriptions in the trial period are not eligible for proration. The subscription is scheduled to be paused.` — Combined trial and scheduled-pause condition.
    /// - `Managed subscriptions are not eligible for proration.` — Managed subscriptions use a separate billing flow.
    /// - `The subscription is either currently on, or has passed the re-bill and can't be prorated.` — The subscription is at or past its re-bill date.
    /// - `The subscription can't be prorated since there are no successful payments posted to it.` — At least one successful payment is required.
    /// - `The subscription can't be prorated as the payment is no longer refundable.` — The refund window for the current period has closed.
    #[serde(rename = "prorationStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_status: Option<String>,
    /// Subscription end date, if set. Null for indefinitely-renewing subscriptions.
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Human-readable format of the subscription end date.
    #[serde(rename = "endDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date_display: Option<String>,
    /// ISO 8601 format of the subscription end date.
    #[serde(rename = "endDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date_display_iso8601: Option<String>,
    /// Number of remaining billing periods. Returns `-1` for indefinite renewal.
    #[serde(rename = "remainingPeriods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_periods: Option<i64>,
    /// Date of the next scheduled charge in epoch milliseconds.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
    /// Human-readable format of the next charge date.
    #[serde(rename = "nextChargeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display: Option<String>,
    /// ISO 8601 format of the next charge date.
    #[serde(rename = "nextChargeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display_iso8601: Option<String>,
    /// Discount amounts broken down by type.
    #[serde(rename = "discountTotals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_totals: Option<EstimateSubscriptionSuccessResponseDiscountTotals>,
    /// Details of the current subscription plan.
    #[serde(rename = "currentPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_plan: Option<EstimateSubscriptionSuccessResponseCurrentPlan>,
    /// Details of the proposed subscription plan.
    #[serde(rename = "proposedPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposed_plan: Option<EstimateSubscriptionSuccessResponseProposedPlan>,
    /// Details of the amount due for the proration.
    #[serde(rename = "amountDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_due: Option<EstimateSubscriptionSuccessResponseAmountDue>,
}

impl EstimateSubscriptionSuccessResponse {
    pub fn builder() -> EstimateSubscriptionSuccessResponseBuilder {
        <EstimateSubscriptionSuccessResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionSuccessResponseBuilder {
    subscription: Option<String>,
    currency: Option<String>,
    timezone: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    is_proratable: Option<bool>,
    proration_status: Option<String>,
    end_date: Option<String>,
    end_date_display: Option<String>,
    end_date_display_iso8601: Option<String>,
    remaining_periods: Option<i64>,
    next_charge_date: Option<i64>,
    next_charge_date_display: Option<String>,
    next_charge_date_display_iso8601: Option<String>,
    discount_totals: Option<EstimateSubscriptionSuccessResponseDiscountTotals>,
    current_plan: Option<EstimateSubscriptionSuccessResponseCurrentPlan>,
    proposed_plan: Option<EstimateSubscriptionSuccessResponseProposedPlan>,
    amount_due: Option<EstimateSubscriptionSuccessResponseAmountDue>,
}

impl EstimateSubscriptionSuccessResponseBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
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

    pub fn is_proratable(mut self, value: bool) -> Self {
        self.is_proratable = Some(value);
        self
    }

    pub fn proration_status(mut self, value: impl Into<String>) -> Self {
        self.proration_status = Some(value.into());
        self
    }

    pub fn end_date(mut self, value: impl Into<String>) -> Self {
        self.end_date = Some(value.into());
        self
    }

    pub fn end_date_display(mut self, value: impl Into<String>) -> Self {
        self.end_date_display = Some(value.into());
        self
    }

    pub fn end_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.end_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn remaining_periods(mut self, value: i64) -> Self {
        self.remaining_periods = Some(value);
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

    pub fn discount_totals(
        mut self,
        value: EstimateSubscriptionSuccessResponseDiscountTotals,
    ) -> Self {
        self.discount_totals = Some(value);
        self
    }

    pub fn current_plan(mut self, value: EstimateSubscriptionSuccessResponseCurrentPlan) -> Self {
        self.current_plan = Some(value);
        self
    }

    pub fn proposed_plan(mut self, value: EstimateSubscriptionSuccessResponseProposedPlan) -> Self {
        self.proposed_plan = Some(value);
        self
    }

    pub fn amount_due(mut self, value: EstimateSubscriptionSuccessResponseAmountDue) -> Self {
        self.amount_due = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionSuccessResponse`].
    pub fn build(self) -> Result<EstimateSubscriptionSuccessResponse, BuildError> {
        Ok(EstimateSubscriptionSuccessResponse {
            subscription: self.subscription,
            currency: self.currency,
            timezone: self.timezone,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            is_proratable: self.is_proratable,
            proration_status: self.proration_status,
            end_date: self.end_date,
            end_date_display: self.end_date_display,
            end_date_display_iso8601: self.end_date_display_iso8601,
            remaining_periods: self.remaining_periods,
            next_charge_date: self.next_charge_date,
            next_charge_date_display: self.next_charge_date_display,
            next_charge_date_display_iso8601: self.next_charge_date_display_iso8601,
            discount_totals: self.discount_totals,
            current_plan: self.current_plan,
            proposed_plan: self.proposed_plan,
            amount_due: self.amount_due,
        })
    }
}
