pub use crate::prelude::*;

/// Details of proration calculations, if applicable.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionResponseSubscriptionsItemProration {
    /// The product path for the subscription item.
    #[serde(rename = "productPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_path: Option<String>,
    /// The currency used for the proration calculations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The start date of the next billing period.
    #[serde(rename = "nextPeriodStartDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub next_period_start_date: Option<DateTime<FixedOffset>>,
    /// The end date of the next billing period.
    #[serde(rename = "nextPeriodEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub next_period_end_date: Option<DateTime<FixedOffset>>,
    /// The remaining days in the previous billing period before the change.
    #[serde(rename = "previousRemainingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub previous_remaining_days: Option<f64>,
    /// The days elapsed in the current billing period.
    #[serde(rename = "periodPastDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub period_past_days: Option<f64>,
    /// The remaining days in the new billing period after the change.
    #[serde(rename = "nextRemainingDays")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_remaining_days: Option<f64>,
    /// Details about the regular billing period.
    #[serde(rename = "regularPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regular_period: Option<UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod>,
    /// Pricing details for the next billing period.
    #[serde(rename = "nextPricePerPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_price_per_period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod>,
    /// Pricing details for the previous billing period.
    #[serde(rename = "previousPricePerPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_price_per_period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod>,
    /// The prorated amount for the used portion of the subscription.
    #[serde(rename = "utilizedAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub utilized_amount: Option<f64>,
    /// The credit amount applied for unused portions.
    #[serde(rename = "creditAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub credit_amount: Option<f64>,
    /// The prorated price for the new item.
    #[serde(rename = "proratedAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorated_amount: Option<f64>,
    /// The charge applied after proration.
    #[serde(rename = "chargeAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub charge_amount: Option<f64>,
    /// The prorated price for the unused portion of the subscription.
    #[serde(rename = "prorateAdjustment")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub prorate_adjustment: Option<f64>,
    /// The refunded amount for unused portions.
    #[serde(rename = "refundAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub refund_amount: Option<f64>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProration {
    pub fn builder() -> UpdateSubscriptionResponseSubscriptionsItemProrationBuilder {
        <UpdateSubscriptionResponseSubscriptionsItemProrationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionResponseSubscriptionsItemProrationBuilder {
    product_path: Option<String>,
    currency: Option<String>,
    next_period_start_date: Option<DateTime<FixedOffset>>,
    next_period_end_date: Option<DateTime<FixedOffset>>,
    previous_remaining_days: Option<f64>,
    period_past_days: Option<f64>,
    next_remaining_days: Option<f64>,
    regular_period: Option<UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod>,
    next_price_per_period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod>,
    previous_price_per_period:
        Option<UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod>,
    utilized_amount: Option<f64>,
    credit_amount: Option<f64>,
    prorated_amount: Option<f64>,
    charge_amount: Option<f64>,
    prorate_adjustment: Option<f64>,
    refund_amount: Option<f64>,
}

impl UpdateSubscriptionResponseSubscriptionsItemProrationBuilder {
    pub fn product_path(mut self, value: impl Into<String>) -> Self {
        self.product_path = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn next_period_start_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.next_period_start_date = Some(value);
        self
    }

    pub fn next_period_end_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.next_period_end_date = Some(value);
        self
    }

    pub fn previous_remaining_days(mut self, value: f64) -> Self {
        self.previous_remaining_days = Some(value);
        self
    }

    pub fn period_past_days(mut self, value: f64) -> Self {
        self.period_past_days = Some(value);
        self
    }

    pub fn next_remaining_days(mut self, value: f64) -> Self {
        self.next_remaining_days = Some(value);
        self
    }

    pub fn regular_period(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProrationRegularPeriod,
    ) -> Self {
        self.regular_period = Some(value);
        self
    }

    pub fn next_price_per_period(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProrationNextPricePerPeriod,
    ) -> Self {
        self.next_price_per_period = Some(value);
        self
    }

    pub fn previous_price_per_period(
        mut self,
        value: UpdateSubscriptionResponseSubscriptionsItemProrationPreviousPricePerPeriod,
    ) -> Self {
        self.previous_price_per_period = Some(value);
        self
    }

    pub fn utilized_amount(mut self, value: f64) -> Self {
        self.utilized_amount = Some(value);
        self
    }

    pub fn credit_amount(mut self, value: f64) -> Self {
        self.credit_amount = Some(value);
        self
    }

    pub fn prorated_amount(mut self, value: f64) -> Self {
        self.prorated_amount = Some(value);
        self
    }

    pub fn charge_amount(mut self, value: f64) -> Self {
        self.charge_amount = Some(value);
        self
    }

    pub fn prorate_adjustment(mut self, value: f64) -> Self {
        self.prorate_adjustment = Some(value);
        self
    }

    pub fn refund_amount(mut self, value: f64) -> Self {
        self.refund_amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionResponseSubscriptionsItemProration`].
    pub fn build(self) -> Result<UpdateSubscriptionResponseSubscriptionsItemProration, BuildError> {
        Ok(UpdateSubscriptionResponseSubscriptionsItemProration {
            product_path: self.product_path,
            currency: self.currency,
            next_period_start_date: self.next_period_start_date,
            next_period_end_date: self.next_period_end_date,
            previous_remaining_days: self.previous_remaining_days,
            period_past_days: self.period_past_days,
            next_remaining_days: self.next_remaining_days,
            regular_period: self.regular_period,
            next_price_per_period: self.next_price_per_period,
            previous_price_per_period: self.previous_price_per_period,
            utilized_amount: self.utilized_amount,
            credit_amount: self.credit_amount,
            prorated_amount: self.prorated_amount,
            charge_amount: self.charge_amount,
            prorate_adjustment: self.prorate_adjustment,
            refund_amount: self.refund_amount,
        })
    }
}
