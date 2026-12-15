pub use crate::prelude::*;

/// Details of the items in the proforma invoice.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProformaInvoiceResponseItems {
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Currency of the items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Timezone of the items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Start date of the period in epoch milliseconds.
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
    /// End date of the period in epoch milliseconds.
    #[serde(rename = "periodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date: Option<i64>,
    /// Human-readable format of the end date.
    #[serde(rename = "periodEndDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display: Option<String>,
    /// End date of the period in ISO 8601 format.
    #[serde(rename = "periodEndDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_end_date_display_iso8601: Option<String>,
    /// End date of the subscription.
    #[serde(rename = "endDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// End date of the subscription in human-readable format.
    #[serde(rename = "endDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date_display: Option<String>,
    /// End date of the subscription in ISO 8601 format.
    #[serde(rename = "endDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date_display_iso8601: Option<String>,
    /// Number of remaining periods.
    #[serde(rename = "remainingPeriods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_periods: Option<i64>,
    /// Next charge date in epoch milliseconds.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
    /// Next charge date in human-readable format.
    #[serde(rename = "nextChargeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display: Option<String>,
    /// Next charge date in ISO 8601 format.
    #[serde(rename = "nextChargeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display_iso8601: Option<String>,
    /// Indicates if the subscription is proratable.
    #[serde(rename = "isProratable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_proratable: Option<bool>,
    /// Proration status of the subscription.
    #[serde(rename = "prorationStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proration_status: Option<String>,
    /// Current plan details.
    #[serde(rename = "currentPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_plan: Option<ProformaInvoiceResponseItemsCurrentPlan>,
    /// Proposed plan details.
    #[serde(rename = "proposedPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposed_plan: Option<ProformaInvoiceResponseItemsProposedPlan>,
    /// Details of the amount due.
    #[serde(rename = "amountDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_due: Option<ProformaInvoiceResponseItemsAmountDue>,
}

impl ProformaInvoiceResponseItems {
    pub fn builder() -> ProformaInvoiceResponseItemsBuilder {
        <ProformaInvoiceResponseItemsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProformaInvoiceResponseItemsBuilder {
    subscription: Option<String>,
    currency: Option<String>,
    timezone: Option<String>,
    period_start_date: Option<i64>,
    period_start_date_display: Option<String>,
    period_start_date_display_iso8601: Option<String>,
    period_end_date: Option<i64>,
    period_end_date_display: Option<String>,
    period_end_date_display_iso8601: Option<String>,
    end_date: Option<String>,
    end_date_display: Option<String>,
    end_date_display_iso8601: Option<String>,
    remaining_periods: Option<i64>,
    next_charge_date: Option<i64>,
    next_charge_date_display: Option<String>,
    next_charge_date_display_iso8601: Option<String>,
    is_proratable: Option<bool>,
    proration_status: Option<String>,
    current_plan: Option<ProformaInvoiceResponseItemsCurrentPlan>,
    proposed_plan: Option<ProformaInvoiceResponseItemsProposedPlan>,
    amount_due: Option<ProformaInvoiceResponseItemsAmountDue>,
}

impl ProformaInvoiceResponseItemsBuilder {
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

    pub fn is_proratable(mut self, value: bool) -> Self {
        self.is_proratable = Some(value);
        self
    }

    pub fn proration_status(mut self, value: impl Into<String>) -> Self {
        self.proration_status = Some(value.into());
        self
    }

    pub fn current_plan(mut self, value: ProformaInvoiceResponseItemsCurrentPlan) -> Self {
        self.current_plan = Some(value);
        self
    }

    pub fn proposed_plan(mut self, value: ProformaInvoiceResponseItemsProposedPlan) -> Self {
        self.proposed_plan = Some(value);
        self
    }

    pub fn amount_due(mut self, value: ProformaInvoiceResponseItemsAmountDue) -> Self {
        self.amount_due = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProformaInvoiceResponseItems`].
    pub fn build(self) -> Result<ProformaInvoiceResponseItems, BuildError> {
        Ok(ProformaInvoiceResponseItems {
            subscription: self.subscription,
            currency: self.currency,
            timezone: self.timezone,
            period_start_date: self.period_start_date,
            period_start_date_display: self.period_start_date_display,
            period_start_date_display_iso8601: self.period_start_date_display_iso8601,
            period_end_date: self.period_end_date,
            period_end_date_display: self.period_end_date_display,
            period_end_date_display_iso8601: self.period_end_date_display_iso8601,
            end_date: self.end_date,
            end_date_display: self.end_date_display,
            end_date_display_iso8601: self.end_date_display_iso8601,
            remaining_periods: self.remaining_periods,
            next_charge_date: self.next_charge_date,
            next_charge_date_display: self.next_charge_date_display,
            next_charge_date_display_iso8601: self.next_charge_date_display_iso8601,
            is_proratable: self.is_proratable,
            proration_status: self.proration_status,
            current_plan: self.current_plan,
            proposed_plan: self.proposed_plan,
            amount_due: self.amount_due,
        })
    }
}
