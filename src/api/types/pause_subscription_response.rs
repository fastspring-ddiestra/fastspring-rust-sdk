pub use crate::prelude::*;

/// Detailed subscription information.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PauseSubscriptionResponse {
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Quote associated with the subscription, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// Unique identifier for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Indicates if the subscription is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Current state of the subscription (e.g., active, paused).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Indicates if the subscription can be paused by the buyer.
    #[serde(rename = "isSubscriptionEligibleForPauseByBuyer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subscription_eligible_for_pause_by_buyer: Option<bool>,
    /// Indicates if a pause is scheduled for the subscription.
    #[serde(rename = "isPauseScheduled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_pause_scheduled: Option<bool>,
    /// Timestamp of the last change in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<i64>,
    /// Value of the last change in milliseconds.
    #[serde(rename = "changedValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_value: Option<i64>,
    /// Timestamp of the last change in seconds.
    #[serde(rename = "changedInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_in_seconds: Option<i64>,
    /// Formatted display of the last change date.
    #[serde(rename = "changedDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display: Option<String>,
    /// ISO 8601 formatted last change date.
    #[serde(rename = "changedDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_iso8601: Option<String>,
    /// Email-friendly formatted last change date.
    #[serde(rename = "changedDisplayEmailEnhancements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements: Option<String>,
    /// Email-friendly formatted last change date with time.
    #[serde(rename = "changedDisplayEmailEnhancementsWithTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_display_email_enhancements_with_time: Option<String>,
    /// Indicates if the subscription is live or in test mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    /// Currency code of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Identifier for the account associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Identifier for the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// SKU of the subscription product, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    /// Display name of the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Quantity of the subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Indicates if the subscription is ad hoc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adhoc: Option<bool>,
    /// Indicates if the subscription auto-renews.
    #[serde(rename = "autoRenew")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_renew: Option<bool>,
    /// Price of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Formatted price of the subscription.
    #[serde(rename = "priceDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_display: Option<String>,
    /// Price in the payout currency.
    #[serde(rename = "priceInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price_in_payout_currency: Option<f64>,
    /// Formatted price in the payout currency.
    #[serde(rename = "priceInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_in_payout_currency_display: Option<String>,
    /// Discount applied to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// Formatted display of the discount.
    #[serde(rename = "discountDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_display: Option<String>,
    /// Discount in the payout currency.
    #[serde(rename = "discountInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount_in_payout_currency: Option<f64>,
    /// Formatted discount in the payout currency.
    #[serde(rename = "discountInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_in_payout_currency_display: Option<String>,
    /// Subtotal of the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display of the subtotal.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted subtotal in the payout currency.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// Timestamp for the next billing date (in milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<i64>,
    /// Value of the next billing date in milliseconds.
    #[serde(rename = "nextValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_value: Option<i64>,
    /// Timestamp for the next billing date in seconds.
    #[serde(rename = "nextInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_in_seconds: Option<i64>,
    /// Formatted display of the next billing date.
    #[serde(rename = "nextDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_display: Option<String>,
    /// ISO 8601 formatted next billing date.
    #[serde(rename = "nextDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_display_iso8601: Option<String>,
    /// End date of the subscription, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Value of the end date of the subscription, if applicable.
    #[serde(rename = "endValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_value: Option<String>,
    /// End date of the subscription in seconds.
    #[serde(rename = "endInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_in_seconds: Option<i64>,
    /// Formatted display of the end date of the subscription.
    #[serde(rename = "endDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_display: Option<String>,
    /// ISO 8601 formatted end date of the subscription.
    #[serde(rename = "endDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_display_iso8601: Option<String>,
    /// Date the subscription was canceled, if applicable.
    #[serde(rename = "canceledDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_date: Option<String>,
    /// Value of the canceled date of the subscription.
    #[serde(rename = "canceledDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_date_value: Option<String>,
    /// Timestamp of the canceled date in seconds.
    #[serde(rename = "canceledDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_date_in_seconds: Option<i64>,
    /// Formatted display of the canceled date.
    #[serde(rename = "canceledDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_date_display: Option<String>,
    /// ISO 8601 formatted canceled date.
    #[serde(rename = "canceledDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_date_display_iso8601: Option<String>,
    /// Date the subscription was deactivated, if applicable.
    #[serde(rename = "deactivationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_date: Option<String>,
    /// Value of the deactivation date of the subscription.
    #[serde(rename = "deactivationDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_date_value: Option<String>,
    /// Deactivation date of the subscription in seconds.
    #[serde(rename = "deactivationDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_date_in_seconds: Option<i64>,
    /// Formatted display of the deactivation date.
    #[serde(rename = "deactivationDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_date_display: Option<String>,
    /// ISO 8601 formatted deactivation date.
    #[serde(rename = "deactivationDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_date_display_iso8601: Option<String>,
    /// Sequence number of the subscription's billing cycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<i64>,
    /// Total number of billing periods, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<String>,
    /// Remaining billing periods, if applicable.
    #[serde(rename = "remainingPeriods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_periods: Option<String>,
    /// Timestamp of the subscription start date in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<i64>,
    /// Value of the subscription start date in milliseconds.
    #[serde(rename = "beginValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_value: Option<i64>,
    /// Subscription start date in seconds.
    #[serde(rename = "beginInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_in_seconds: Option<i64>,
    /// Formatted display of the subscription start date.
    #[serde(rename = "beginDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_display: Option<String>,
    /// ISO 8601 formatted subscription start date.
    #[serde(rename = "beginDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_display_iso8601: Option<String>,
    /// Email-friendly formatted subscription start date.
    #[serde(rename = "beginDisplayEmailEnhancements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_display_email_enhancements: Option<String>,
    /// Email-friendly formatted subscription start date with time.
    #[serde(rename = "beginDisplayEmailEnhancementsWithTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin_display_email_enhancements_with_time: Option<String>,
    /// Email-friendly formatted next billing date.
    #[serde(rename = "nextDisplayEmailEnhancements")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_display_email_enhancements: Option<String>,
    /// Email-friendly formatted next billing date with time.
    #[serde(rename = "nextDisplayEmailEnhancementsWithTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_display_email_enhancements_with_time: Option<String>,
    /// Unit of the billing interval (e.g., year, month).
    #[serde(rename = "intervalUnit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit: Option<String>,
    /// Abbreviation for the billing interval unit.
    #[serde(rename = "intervalUnitAbbreviation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_unit_abbreviation: Option<String>,
    /// Length of the billing interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Indicates if the interval length is greater than one.
    #[serde(rename = "intervalLengthGtOne")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length_gt_one: Option<bool>,
    /// Currency for the next charge.
    #[serde(rename = "nextChargeCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_currency: Option<String>,
    /// Timestamp for the next charge date in milliseconds.
    #[serde(rename = "nextChargeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date: Option<i64>,
    /// Value of the next charge date in milliseconds.
    #[serde(rename = "nextChargeDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_value: Option<i64>,
    /// Next charge date in seconds.
    #[serde(rename = "nextChargeDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_in_seconds: Option<i64>,
    /// Formatted display of the next charge date.
    #[serde(rename = "nextChargeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display: Option<String>,
    /// ISO 8601 formatted next charge date.
    #[serde(rename = "nextChargeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_date_display_iso8601: Option<String>,
    /// Pre-tax amount of the next charge.
    #[serde(rename = "nextChargePreTax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_charge_pre_tax: Option<f64>,
    /// Formatted pre-tax amount of the next charge.
    #[serde(rename = "nextChargePreTaxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_pre_tax_display: Option<String>,
    /// Pre-tax amount of the next charge in the payout currency.
    #[serde(rename = "nextChargePreTaxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_charge_pre_tax_in_payout_currency: Option<f64>,
    /// Formatted pre-tax amount in the payout currency.
    #[serde(rename = "nextChargePreTaxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_pre_tax_in_payout_currency_display: Option<String>,
    /// Total amount of the next charge.
    #[serde(rename = "nextChargeTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_charge_total: Option<f64>,
    /// Formatted total amount of the next charge.
    #[serde(rename = "nextChargeTotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_total_display: Option<String>,
    /// Total amount in the payout currency.
    #[serde(rename = "nextChargeTotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub next_charge_total_in_payout_currency: Option<f64>,
    /// Formatted total amount in the payout currency.
    #[serde(rename = "nextChargeTotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_charge_total_in_payout_currency_display: Option<String>,
    /// Type of the next notification (e.g., PAYMENT_REMINDER).
    #[serde(rename = "nextNotificationType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_type: Option<String>,
    /// Timestamp for the next notification date in milliseconds.
    #[serde(rename = "nextNotificationDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_date: Option<i64>,
    /// Value of the next notification date in milliseconds.
    #[serde(rename = "nextNotificationDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_date_value: Option<i64>,
    /// Next notification date in seconds.
    #[serde(rename = "nextNotificationDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_date_in_seconds: Option<i64>,
    /// Formatted display of the next notification date.
    #[serde(rename = "nextNotificationDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_date_display: Option<String>,
    /// ISO 8601 formatted next notification date.
    #[serde(rename = "nextNotificationDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_notification_date_display_iso8601: Option<String>,
    /// Details about the payment reminder interval.
    #[serde(rename = "paymentReminder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_reminder: Option<PauseSubscriptionResponsePaymentReminder>,
    /// Details about overdue payment settings.
    #[serde(rename = "paymentOverdue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_overdue: Option<PauseSubscriptionResponsePaymentOverdue>,
    /// Settings related to subscription cancellation.
    #[serde(rename = "cancellationSetting")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation_setting: Option<PauseSubscriptionResponseCancellationSetting>,
    /// Timestamp of the pause date in milliseconds.
    #[serde(rename = "pauseDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_date: Option<i64>,
    /// Value of the pause date in milliseconds.
    #[serde(rename = "pauseDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_date_value: Option<i64>,
    /// Pause date in seconds.
    #[serde(rename = "pauseDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_date_in_seconds: Option<i64>,
    /// Formatted display of the pause date.
    #[serde(rename = "pauseDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_date_display: Option<String>,
    /// ISO 8601 formatted pause date.
    #[serde(rename = "pauseDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_date_display_iso8601: Option<String>,
    /// Timestamp of the resume date in milliseconds.
    #[serde(rename = "resumeDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_date: Option<i64>,
    /// Value of the resume date in milliseconds.
    #[serde(rename = "resumeDateValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_date_value: Option<i64>,
    /// Resume date in seconds.
    #[serde(rename = "resumeDateInSeconds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_date_in_seconds: Option<i64>,
    /// Formatted display of the resume date.
    #[serde(rename = "resumeDateDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_date_display: Option<String>,
    /// ISO 8601 formatted resume date.
    #[serde(rename = "resumeDateDisplayISO8601")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_date_display_iso8601: Option<String>,
    /// Fulfillment details for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fulfillments: Option<HashMap<String, serde_json::Value>>,
    /// Array of instruction objects providing details about subscription periods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<Vec<PauseSubscriptionResponseInstructionsItem>>,
    /// Unique identifier for the initial order associated with the subscription.
    #[serde(rename = "initialOrderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_order_id: Option<String>,
    /// Reference number for the initial order associated with the subscription.
    #[serde(rename = "initialOrderReference")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_order_reference: Option<String>,
    /// Action performed on the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Result of the action performed, indicating success or failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl PauseSubscriptionResponse {
    pub fn builder() -> PauseSubscriptionResponseBuilder {
        <PauseSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseSubscriptionResponseBuilder {
    id: Option<String>,
    quote: Option<String>,
    subscription: Option<String>,
    active: Option<bool>,
    state: Option<String>,
    is_subscription_eligible_for_pause_by_buyer: Option<bool>,
    is_pause_scheduled: Option<bool>,
    changed: Option<i64>,
    changed_value: Option<i64>,
    changed_in_seconds: Option<i64>,
    changed_display: Option<String>,
    changed_display_iso8601: Option<String>,
    changed_display_email_enhancements: Option<String>,
    changed_display_email_enhancements_with_time: Option<String>,
    live: Option<bool>,
    currency: Option<String>,
    account: Option<String>,
    product: Option<String>,
    sku: Option<String>,
    display: Option<String>,
    quantity: Option<i64>,
    adhoc: Option<bool>,
    auto_renew: Option<bool>,
    price: Option<f64>,
    price_display: Option<String>,
    price_in_payout_currency: Option<f64>,
    price_in_payout_currency_display: Option<String>,
    discount: Option<f64>,
    discount_display: Option<String>,
    discount_in_payout_currency: Option<f64>,
    discount_in_payout_currency_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    next: Option<i64>,
    next_value: Option<i64>,
    next_in_seconds: Option<i64>,
    next_display: Option<String>,
    next_display_iso8601: Option<String>,
    end: Option<String>,
    end_value: Option<String>,
    end_in_seconds: Option<i64>,
    end_display: Option<String>,
    end_display_iso8601: Option<String>,
    canceled_date: Option<String>,
    canceled_date_value: Option<String>,
    canceled_date_in_seconds: Option<i64>,
    canceled_date_display: Option<String>,
    canceled_date_display_iso8601: Option<String>,
    deactivation_date: Option<String>,
    deactivation_date_value: Option<String>,
    deactivation_date_in_seconds: Option<i64>,
    deactivation_date_display: Option<String>,
    deactivation_date_display_iso8601: Option<String>,
    sequence: Option<i64>,
    periods: Option<String>,
    remaining_periods: Option<String>,
    begin: Option<i64>,
    begin_value: Option<i64>,
    begin_in_seconds: Option<i64>,
    begin_display: Option<String>,
    begin_display_iso8601: Option<String>,
    begin_display_email_enhancements: Option<String>,
    begin_display_email_enhancements_with_time: Option<String>,
    next_display_email_enhancements: Option<String>,
    next_display_email_enhancements_with_time: Option<String>,
    interval_unit: Option<String>,
    interval_unit_abbreviation: Option<String>,
    interval_length: Option<i64>,
    interval_length_gt_one: Option<bool>,
    next_charge_currency: Option<String>,
    next_charge_date: Option<i64>,
    next_charge_date_value: Option<i64>,
    next_charge_date_in_seconds: Option<i64>,
    next_charge_date_display: Option<String>,
    next_charge_date_display_iso8601: Option<String>,
    next_charge_pre_tax: Option<f64>,
    next_charge_pre_tax_display: Option<String>,
    next_charge_pre_tax_in_payout_currency: Option<f64>,
    next_charge_pre_tax_in_payout_currency_display: Option<String>,
    next_charge_total: Option<f64>,
    next_charge_total_display: Option<String>,
    next_charge_total_in_payout_currency: Option<f64>,
    next_charge_total_in_payout_currency_display: Option<String>,
    next_notification_type: Option<String>,
    next_notification_date: Option<i64>,
    next_notification_date_value: Option<i64>,
    next_notification_date_in_seconds: Option<i64>,
    next_notification_date_display: Option<String>,
    next_notification_date_display_iso8601: Option<String>,
    payment_reminder: Option<PauseSubscriptionResponsePaymentReminder>,
    payment_overdue: Option<PauseSubscriptionResponsePaymentOverdue>,
    cancellation_setting: Option<PauseSubscriptionResponseCancellationSetting>,
    pause_date: Option<i64>,
    pause_date_value: Option<i64>,
    pause_date_in_seconds: Option<i64>,
    pause_date_display: Option<String>,
    pause_date_display_iso8601: Option<String>,
    resume_date: Option<i64>,
    resume_date_value: Option<i64>,
    resume_date_in_seconds: Option<i64>,
    resume_date_display: Option<String>,
    resume_date_display_iso8601: Option<String>,
    fulfillments: Option<HashMap<String, serde_json::Value>>,
    instructions: Option<Vec<PauseSubscriptionResponseInstructionsItem>>,
    initial_order_id: Option<String>,
    initial_order_reference: Option<String>,
    action: Option<String>,
    result: Option<String>,
}

impl PauseSubscriptionResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn quote(mut self, value: impl Into<String>) -> Self {
        self.quote = Some(value.into());
        self
    }

    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn is_subscription_eligible_for_pause_by_buyer(mut self, value: bool) -> Self {
        self.is_subscription_eligible_for_pause_by_buyer = Some(value);
        self
    }

    pub fn is_pause_scheduled(mut self, value: bool) -> Self {
        self.is_pause_scheduled = Some(value);
        self
    }

    pub fn changed(mut self, value: i64) -> Self {
        self.changed = Some(value);
        self
    }

    pub fn changed_value(mut self, value: i64) -> Self {
        self.changed_value = Some(value);
        self
    }

    pub fn changed_in_seconds(mut self, value: i64) -> Self {
        self.changed_in_seconds = Some(value);
        self
    }

    pub fn changed_display(mut self, value: impl Into<String>) -> Self {
        self.changed_display = Some(value.into());
        self
    }

    pub fn changed_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.changed_display_iso8601 = Some(value.into());
        self
    }

    pub fn changed_display_email_enhancements(mut self, value: impl Into<String>) -> Self {
        self.changed_display_email_enhancements = Some(value.into());
        self
    }

    pub fn changed_display_email_enhancements_with_time(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.changed_display_email_enhancements_with_time = Some(value.into());
        self
    }

    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn sku(mut self, value: impl Into<String>) -> Self {
        self.sku = Some(value.into());
        self
    }

    pub fn display(mut self, value: impl Into<String>) -> Self {
        self.display = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn adhoc(mut self, value: bool) -> Self {
        self.adhoc = Some(value);
        self
    }

    pub fn auto_renew(mut self, value: bool) -> Self {
        self.auto_renew = Some(value);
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

    pub fn price_in_payout_currency(mut self, value: f64) -> Self {
        self.price_in_payout_currency = Some(value);
        self
    }

    pub fn price_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.price_in_payout_currency_display = Some(value.into());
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

    pub fn discount_in_payout_currency(mut self, value: f64) -> Self {
        self.discount_in_payout_currency = Some(value);
        self
    }

    pub fn discount_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.discount_in_payout_currency_display = Some(value.into());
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

    pub fn subtotal_in_payout_currency(mut self, value: f64) -> Self {
        self.subtotal_in_payout_currency = Some(value);
        self
    }

    pub fn subtotal_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.subtotal_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn next(mut self, value: i64) -> Self {
        self.next = Some(value);
        self
    }

    pub fn next_value(mut self, value: i64) -> Self {
        self.next_value = Some(value);
        self
    }

    pub fn next_in_seconds(mut self, value: i64) -> Self {
        self.next_in_seconds = Some(value);
        self
    }

    pub fn next_display(mut self, value: impl Into<String>) -> Self {
        self.next_display = Some(value.into());
        self
    }

    pub fn next_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.next_display_iso8601 = Some(value.into());
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn end_value(mut self, value: impl Into<String>) -> Self {
        self.end_value = Some(value.into());
        self
    }

    pub fn end_in_seconds(mut self, value: i64) -> Self {
        self.end_in_seconds = Some(value);
        self
    }

    pub fn end_display(mut self, value: impl Into<String>) -> Self {
        self.end_display = Some(value.into());
        self
    }

    pub fn end_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.end_display_iso8601 = Some(value.into());
        self
    }

    pub fn canceled_date(mut self, value: impl Into<String>) -> Self {
        self.canceled_date = Some(value.into());
        self
    }

    pub fn canceled_date_value(mut self, value: impl Into<String>) -> Self {
        self.canceled_date_value = Some(value.into());
        self
    }

    pub fn canceled_date_in_seconds(mut self, value: i64) -> Self {
        self.canceled_date_in_seconds = Some(value);
        self
    }

    pub fn canceled_date_display(mut self, value: impl Into<String>) -> Self {
        self.canceled_date_display = Some(value.into());
        self
    }

    pub fn canceled_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.canceled_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn deactivation_date(mut self, value: impl Into<String>) -> Self {
        self.deactivation_date = Some(value.into());
        self
    }

    pub fn deactivation_date_value(mut self, value: impl Into<String>) -> Self {
        self.deactivation_date_value = Some(value.into());
        self
    }

    pub fn deactivation_date_in_seconds(mut self, value: i64) -> Self {
        self.deactivation_date_in_seconds = Some(value);
        self
    }

    pub fn deactivation_date_display(mut self, value: impl Into<String>) -> Self {
        self.deactivation_date_display = Some(value.into());
        self
    }

    pub fn deactivation_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.deactivation_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn sequence(mut self, value: i64) -> Self {
        self.sequence = Some(value);
        self
    }

    pub fn periods(mut self, value: impl Into<String>) -> Self {
        self.periods = Some(value.into());
        self
    }

    pub fn remaining_periods(mut self, value: impl Into<String>) -> Self {
        self.remaining_periods = Some(value.into());
        self
    }

    pub fn begin(mut self, value: i64) -> Self {
        self.begin = Some(value);
        self
    }

    pub fn begin_value(mut self, value: i64) -> Self {
        self.begin_value = Some(value);
        self
    }

    pub fn begin_in_seconds(mut self, value: i64) -> Self {
        self.begin_in_seconds = Some(value);
        self
    }

    pub fn begin_display(mut self, value: impl Into<String>) -> Self {
        self.begin_display = Some(value.into());
        self
    }

    pub fn begin_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.begin_display_iso8601 = Some(value.into());
        self
    }

    pub fn begin_display_email_enhancements(mut self, value: impl Into<String>) -> Self {
        self.begin_display_email_enhancements = Some(value.into());
        self
    }

    pub fn begin_display_email_enhancements_with_time(mut self, value: impl Into<String>) -> Self {
        self.begin_display_email_enhancements_with_time = Some(value.into());
        self
    }

    pub fn next_display_email_enhancements(mut self, value: impl Into<String>) -> Self {
        self.next_display_email_enhancements = Some(value.into());
        self
    }

    pub fn next_display_email_enhancements_with_time(mut self, value: impl Into<String>) -> Self {
        self.next_display_email_enhancements_with_time = Some(value.into());
        self
    }

    pub fn interval_unit(mut self, value: impl Into<String>) -> Self {
        self.interval_unit = Some(value.into());
        self
    }

    pub fn interval_unit_abbreviation(mut self, value: impl Into<String>) -> Self {
        self.interval_unit_abbreviation = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn interval_length_gt_one(mut self, value: bool) -> Self {
        self.interval_length_gt_one = Some(value);
        self
    }

    pub fn next_charge_currency(mut self, value: impl Into<String>) -> Self {
        self.next_charge_currency = Some(value.into());
        self
    }

    pub fn next_charge_date(mut self, value: i64) -> Self {
        self.next_charge_date = Some(value);
        self
    }

    pub fn next_charge_date_value(mut self, value: i64) -> Self {
        self.next_charge_date_value = Some(value);
        self
    }

    pub fn next_charge_date_in_seconds(mut self, value: i64) -> Self {
        self.next_charge_date_in_seconds = Some(value);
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

    pub fn next_charge_pre_tax(mut self, value: f64) -> Self {
        self.next_charge_pre_tax = Some(value);
        self
    }

    pub fn next_charge_pre_tax_display(mut self, value: impl Into<String>) -> Self {
        self.next_charge_pre_tax_display = Some(value.into());
        self
    }

    pub fn next_charge_pre_tax_in_payout_currency(mut self, value: f64) -> Self {
        self.next_charge_pre_tax_in_payout_currency = Some(value);
        self
    }

    pub fn next_charge_pre_tax_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.next_charge_pre_tax_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn next_charge_total(mut self, value: f64) -> Self {
        self.next_charge_total = Some(value);
        self
    }

    pub fn next_charge_total_display(mut self, value: impl Into<String>) -> Self {
        self.next_charge_total_display = Some(value.into());
        self
    }

    pub fn next_charge_total_in_payout_currency(mut self, value: f64) -> Self {
        self.next_charge_total_in_payout_currency = Some(value);
        self
    }

    pub fn next_charge_total_in_payout_currency_display(
        mut self,
        value: impl Into<String>,
    ) -> Self {
        self.next_charge_total_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn next_notification_type(mut self, value: impl Into<String>) -> Self {
        self.next_notification_type = Some(value.into());
        self
    }

    pub fn next_notification_date(mut self, value: i64) -> Self {
        self.next_notification_date = Some(value);
        self
    }

    pub fn next_notification_date_value(mut self, value: i64) -> Self {
        self.next_notification_date_value = Some(value);
        self
    }

    pub fn next_notification_date_in_seconds(mut self, value: i64) -> Self {
        self.next_notification_date_in_seconds = Some(value);
        self
    }

    pub fn next_notification_date_display(mut self, value: impl Into<String>) -> Self {
        self.next_notification_date_display = Some(value.into());
        self
    }

    pub fn next_notification_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.next_notification_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn payment_reminder(mut self, value: PauseSubscriptionResponsePaymentReminder) -> Self {
        self.payment_reminder = Some(value);
        self
    }

    pub fn payment_overdue(mut self, value: PauseSubscriptionResponsePaymentOverdue) -> Self {
        self.payment_overdue = Some(value);
        self
    }

    pub fn cancellation_setting(
        mut self,
        value: PauseSubscriptionResponseCancellationSetting,
    ) -> Self {
        self.cancellation_setting = Some(value);
        self
    }

    pub fn pause_date(mut self, value: i64) -> Self {
        self.pause_date = Some(value);
        self
    }

    pub fn pause_date_value(mut self, value: i64) -> Self {
        self.pause_date_value = Some(value);
        self
    }

    pub fn pause_date_in_seconds(mut self, value: i64) -> Self {
        self.pause_date_in_seconds = Some(value);
        self
    }

    pub fn pause_date_display(mut self, value: impl Into<String>) -> Self {
        self.pause_date_display = Some(value.into());
        self
    }

    pub fn pause_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.pause_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn resume_date(mut self, value: i64) -> Self {
        self.resume_date = Some(value);
        self
    }

    pub fn resume_date_value(mut self, value: i64) -> Self {
        self.resume_date_value = Some(value);
        self
    }

    pub fn resume_date_in_seconds(mut self, value: i64) -> Self {
        self.resume_date_in_seconds = Some(value);
        self
    }

    pub fn resume_date_display(mut self, value: impl Into<String>) -> Self {
        self.resume_date_display = Some(value.into());
        self
    }

    pub fn resume_date_display_iso8601(mut self, value: impl Into<String>) -> Self {
        self.resume_date_display_iso8601 = Some(value.into());
        self
    }

    pub fn fulfillments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.fulfillments = Some(value);
        self
    }

    pub fn instructions(mut self, value: Vec<PauseSubscriptionResponseInstructionsItem>) -> Self {
        self.instructions = Some(value);
        self
    }

    pub fn initial_order_id(mut self, value: impl Into<String>) -> Self {
        self.initial_order_id = Some(value.into());
        self
    }

    pub fn initial_order_reference(mut self, value: impl Into<String>) -> Self {
        self.initial_order_reference = Some(value.into());
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PauseSubscriptionResponse`].
    pub fn build(self) -> Result<PauseSubscriptionResponse, BuildError> {
        Ok(PauseSubscriptionResponse {
            id: self.id,
            quote: self.quote,
            subscription: self.subscription,
            active: self.active,
            state: self.state,
            is_subscription_eligible_for_pause_by_buyer: self
                .is_subscription_eligible_for_pause_by_buyer,
            is_pause_scheduled: self.is_pause_scheduled,
            changed: self.changed,
            changed_value: self.changed_value,
            changed_in_seconds: self.changed_in_seconds,
            changed_display: self.changed_display,
            changed_display_iso8601: self.changed_display_iso8601,
            changed_display_email_enhancements: self.changed_display_email_enhancements,
            changed_display_email_enhancements_with_time: self
                .changed_display_email_enhancements_with_time,
            live: self.live,
            currency: self.currency,
            account: self.account,
            product: self.product,
            sku: self.sku,
            display: self.display,
            quantity: self.quantity,
            adhoc: self.adhoc,
            auto_renew: self.auto_renew,
            price: self.price,
            price_display: self.price_display,
            price_in_payout_currency: self.price_in_payout_currency,
            price_in_payout_currency_display: self.price_in_payout_currency_display,
            discount: self.discount,
            discount_display: self.discount_display,
            discount_in_payout_currency: self.discount_in_payout_currency,
            discount_in_payout_currency_display: self.discount_in_payout_currency_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            next: self.next,
            next_value: self.next_value,
            next_in_seconds: self.next_in_seconds,
            next_display: self.next_display,
            next_display_iso8601: self.next_display_iso8601,
            end: self.end,
            end_value: self.end_value,
            end_in_seconds: self.end_in_seconds,
            end_display: self.end_display,
            end_display_iso8601: self.end_display_iso8601,
            canceled_date: self.canceled_date,
            canceled_date_value: self.canceled_date_value,
            canceled_date_in_seconds: self.canceled_date_in_seconds,
            canceled_date_display: self.canceled_date_display,
            canceled_date_display_iso8601: self.canceled_date_display_iso8601,
            deactivation_date: self.deactivation_date,
            deactivation_date_value: self.deactivation_date_value,
            deactivation_date_in_seconds: self.deactivation_date_in_seconds,
            deactivation_date_display: self.deactivation_date_display,
            deactivation_date_display_iso8601: self.deactivation_date_display_iso8601,
            sequence: self.sequence,
            periods: self.periods,
            remaining_periods: self.remaining_periods,
            begin: self.begin,
            begin_value: self.begin_value,
            begin_in_seconds: self.begin_in_seconds,
            begin_display: self.begin_display,
            begin_display_iso8601: self.begin_display_iso8601,
            begin_display_email_enhancements: self.begin_display_email_enhancements,
            begin_display_email_enhancements_with_time: self
                .begin_display_email_enhancements_with_time,
            next_display_email_enhancements: self.next_display_email_enhancements,
            next_display_email_enhancements_with_time: self
                .next_display_email_enhancements_with_time,
            interval_unit: self.interval_unit,
            interval_unit_abbreviation: self.interval_unit_abbreviation,
            interval_length: self.interval_length,
            interval_length_gt_one: self.interval_length_gt_one,
            next_charge_currency: self.next_charge_currency,
            next_charge_date: self.next_charge_date,
            next_charge_date_value: self.next_charge_date_value,
            next_charge_date_in_seconds: self.next_charge_date_in_seconds,
            next_charge_date_display: self.next_charge_date_display,
            next_charge_date_display_iso8601: self.next_charge_date_display_iso8601,
            next_charge_pre_tax: self.next_charge_pre_tax,
            next_charge_pre_tax_display: self.next_charge_pre_tax_display,
            next_charge_pre_tax_in_payout_currency: self.next_charge_pre_tax_in_payout_currency,
            next_charge_pre_tax_in_payout_currency_display: self
                .next_charge_pre_tax_in_payout_currency_display,
            next_charge_total: self.next_charge_total,
            next_charge_total_display: self.next_charge_total_display,
            next_charge_total_in_payout_currency: self.next_charge_total_in_payout_currency,
            next_charge_total_in_payout_currency_display: self
                .next_charge_total_in_payout_currency_display,
            next_notification_type: self.next_notification_type,
            next_notification_date: self.next_notification_date,
            next_notification_date_value: self.next_notification_date_value,
            next_notification_date_in_seconds: self.next_notification_date_in_seconds,
            next_notification_date_display: self.next_notification_date_display,
            next_notification_date_display_iso8601: self.next_notification_date_display_iso8601,
            payment_reminder: self.payment_reminder,
            payment_overdue: self.payment_overdue,
            cancellation_setting: self.cancellation_setting,
            pause_date: self.pause_date,
            pause_date_value: self.pause_date_value,
            pause_date_in_seconds: self.pause_date_in_seconds,
            pause_date_display: self.pause_date_display,
            pause_date_display_iso8601: self.pause_date_display_iso8601,
            resume_date: self.resume_date,
            resume_date_value: self.resume_date_value,
            resume_date_in_seconds: self.resume_date_in_seconds,
            resume_date_display: self.resume_date_display,
            resume_date_display_iso8601: self.resume_date_display_iso8601,
            fulfillments: self.fulfillments,
            instructions: self.instructions,
            initial_order_id: self.initial_order_id,
            initial_order_reference: self.initial_order_reference,
            action: self.action,
            result: self.result,
        })
    }
}
