pub use crate::prelude::*;

/// Type of webhook/event triggered by actions within FastSpring.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventType {
    AccountCreated,
    AccountUpdated,
    FulfillmentCreated,
    MailingListEntryUpdated,
    OrderApprovalPending,
    OrderCanceled,
    OrderChargeCompleted,
    OrderCompleted,
    OrderFailed,
    OrderPaymentPending,
    OrderReferenceCreated,
    PayoutEntryCreated,
    ReturnCreated,
    SubscriptionActivated,
    SubscriptionCanceled,
    SubscriptionChargeCompleted,
    SubscriptionChargeFailed,
    SubscriptionDeactivated,
    SubscriptionPaymentOverdue,
    SubscriptionPaymentReminder,
    SubscriptionTrialReminder,
    SubscriptionUpdated,
    SubscriptionUncanceled,
    SubscriptionPaused,
    SubscriptionResumed,
    TaxIdValidationCompleted,
    InvoiceCreated,
    InvoiceStatusChanged,
    QuoteCreated,
    QuoteCompleted,
    QuoteCanceled,
    QuoteExpired,
    QuoteStatusChanged,
    QuoteUpdated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AccountCreated => serializer.serialize_str("account.created"),
            Self::AccountUpdated => serializer.serialize_str("account.updated"),
            Self::FulfillmentCreated => serializer.serialize_str("fulfillment.created"),
            Self::MailingListEntryUpdated => serializer.serialize_str("mailingListEntry.updated"),
            Self::OrderApprovalPending => serializer.serialize_str("order.approval.pending"),
            Self::OrderCanceled => serializer.serialize_str("order.canceled"),
            Self::OrderChargeCompleted => serializer.serialize_str("order.charge.completed"),
            Self::OrderCompleted => serializer.serialize_str("order.completed"),
            Self::OrderFailed => serializer.serialize_str("order.failed"),
            Self::OrderPaymentPending => serializer.serialize_str("order.payment.pending"),
            Self::OrderReferenceCreated => serializer.serialize_str("order.reference.created"),
            Self::PayoutEntryCreated => serializer.serialize_str("payoutEntry.created"),
            Self::ReturnCreated => serializer.serialize_str("return.created"),
            Self::SubscriptionActivated => serializer.serialize_str("subscription.activated"),
            Self::SubscriptionCanceled => serializer.serialize_str("subscription.canceled"),
            Self::SubscriptionChargeCompleted => {
                serializer.serialize_str("subscription.charge.completed")
            }
            Self::SubscriptionChargeFailed => {
                serializer.serialize_str("subscription.charge.failed")
            }
            Self::SubscriptionDeactivated => serializer.serialize_str("subscription.deactivated"),
            Self::SubscriptionPaymentOverdue => {
                serializer.serialize_str("subscription.payment.overdue")
            }
            Self::SubscriptionPaymentReminder => {
                serializer.serialize_str("subscription.payment.reminder")
            }
            Self::SubscriptionTrialReminder => {
                serializer.serialize_str("subscription.trial.reminder")
            }
            Self::SubscriptionUpdated => serializer.serialize_str("subscription.updated"),
            Self::SubscriptionUncanceled => serializer.serialize_str("subscription.uncanceled"),
            Self::SubscriptionPaused => serializer.serialize_str("subscription.paused"),
            Self::SubscriptionResumed => serializer.serialize_str("subscription.resumed"),
            Self::TaxIdValidationCompleted => {
                serializer.serialize_str("taxId.validation.completed")
            }
            Self::InvoiceCreated => serializer.serialize_str("invoice.created"),
            Self::InvoiceStatusChanged => serializer.serialize_str("invoice.statusChanged"),
            Self::QuoteCreated => serializer.serialize_str("quote.created"),
            Self::QuoteCompleted => serializer.serialize_str("quote.completed"),
            Self::QuoteCanceled => serializer.serialize_str("quote.canceled"),
            Self::QuoteExpired => serializer.serialize_str("quote.expired"),
            Self::QuoteStatusChanged => serializer.serialize_str("quote.statusChanged"),
            Self::QuoteUpdated => serializer.serialize_str("quote.updated"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EventType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "account.created" => Ok(Self::AccountCreated),
            "account.updated" => Ok(Self::AccountUpdated),
            "fulfillment.created" => Ok(Self::FulfillmentCreated),
            "mailingListEntry.updated" => Ok(Self::MailingListEntryUpdated),
            "order.approval.pending" => Ok(Self::OrderApprovalPending),
            "order.canceled" => Ok(Self::OrderCanceled),
            "order.charge.completed" => Ok(Self::OrderChargeCompleted),
            "order.completed" => Ok(Self::OrderCompleted),
            "order.failed" => Ok(Self::OrderFailed),
            "order.payment.pending" => Ok(Self::OrderPaymentPending),
            "order.reference.created" => Ok(Self::OrderReferenceCreated),
            "payoutEntry.created" => Ok(Self::PayoutEntryCreated),
            "return.created" => Ok(Self::ReturnCreated),
            "subscription.activated" => Ok(Self::SubscriptionActivated),
            "subscription.canceled" => Ok(Self::SubscriptionCanceled),
            "subscription.charge.completed" => Ok(Self::SubscriptionChargeCompleted),
            "subscription.charge.failed" => Ok(Self::SubscriptionChargeFailed),
            "subscription.deactivated" => Ok(Self::SubscriptionDeactivated),
            "subscription.payment.overdue" => Ok(Self::SubscriptionPaymentOverdue),
            "subscription.payment.reminder" => Ok(Self::SubscriptionPaymentReminder),
            "subscription.trial.reminder" => Ok(Self::SubscriptionTrialReminder),
            "subscription.updated" => Ok(Self::SubscriptionUpdated),
            "subscription.uncanceled" => Ok(Self::SubscriptionUncanceled),
            "subscription.paused" => Ok(Self::SubscriptionPaused),
            "subscription.resumed" => Ok(Self::SubscriptionResumed),
            "taxId.validation.completed" => Ok(Self::TaxIdValidationCompleted),
            "invoice.created" => Ok(Self::InvoiceCreated),
            "invoice.statusChanged" => Ok(Self::InvoiceStatusChanged),
            "quote.created" => Ok(Self::QuoteCreated),
            "quote.completed" => Ok(Self::QuoteCompleted),
            "quote.canceled" => Ok(Self::QuoteCanceled),
            "quote.expired" => Ok(Self::QuoteExpired),
            "quote.statusChanged" => Ok(Self::QuoteStatusChanged),
            "quote.updated" => Ok(Self::QuoteUpdated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccountCreated => write!(f, "account.created"),
            Self::AccountUpdated => write!(f, "account.updated"),
            Self::FulfillmentCreated => write!(f, "fulfillment.created"),
            Self::MailingListEntryUpdated => write!(f, "mailingListEntry.updated"),
            Self::OrderApprovalPending => write!(f, "order.approval.pending"),
            Self::OrderCanceled => write!(f, "order.canceled"),
            Self::OrderChargeCompleted => write!(f, "order.charge.completed"),
            Self::OrderCompleted => write!(f, "order.completed"),
            Self::OrderFailed => write!(f, "order.failed"),
            Self::OrderPaymentPending => write!(f, "order.payment.pending"),
            Self::OrderReferenceCreated => write!(f, "order.reference.created"),
            Self::PayoutEntryCreated => write!(f, "payoutEntry.created"),
            Self::ReturnCreated => write!(f, "return.created"),
            Self::SubscriptionActivated => write!(f, "subscription.activated"),
            Self::SubscriptionCanceled => write!(f, "subscription.canceled"),
            Self::SubscriptionChargeCompleted => write!(f, "subscription.charge.completed"),
            Self::SubscriptionChargeFailed => write!(f, "subscription.charge.failed"),
            Self::SubscriptionDeactivated => write!(f, "subscription.deactivated"),
            Self::SubscriptionPaymentOverdue => write!(f, "subscription.payment.overdue"),
            Self::SubscriptionPaymentReminder => write!(f, "subscription.payment.reminder"),
            Self::SubscriptionTrialReminder => write!(f, "subscription.trial.reminder"),
            Self::SubscriptionUpdated => write!(f, "subscription.updated"),
            Self::SubscriptionUncanceled => write!(f, "subscription.uncanceled"),
            Self::SubscriptionPaused => write!(f, "subscription.paused"),
            Self::SubscriptionResumed => write!(f, "subscription.resumed"),
            Self::TaxIdValidationCompleted => write!(f, "taxId.validation.completed"),
            Self::InvoiceCreated => write!(f, "invoice.created"),
            Self::InvoiceStatusChanged => write!(f, "invoice.statusChanged"),
            Self::QuoteCreated => write!(f, "quote.created"),
            Self::QuoteCompleted => write!(f, "quote.completed"),
            Self::QuoteCanceled => write!(f, "quote.canceled"),
            Self::QuoteExpired => write!(f, "quote.expired"),
            Self::QuoteStatusChanged => write!(f, "quote.statusChanged"),
            Self::QuoteUpdated => write!(f, "quote.updated"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
