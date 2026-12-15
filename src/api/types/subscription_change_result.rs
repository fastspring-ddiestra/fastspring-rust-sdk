pub use crate::prelude::*;

/// Polymorphic result. Contains 'status' for execution, or full plan details for preview.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubscriptionChangeResult {
    /// The subscription ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<String>,
    /// Returned during execution or failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Error details if the operation failed for this subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<SubscriptionChangeResultError>,
    #[serde(rename = "currentPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_plan: Option<PlanSnapshot>,
    #[serde(rename = "proposedPlan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposed_plan: Option<PlanSnapshot>,
    #[serde(rename = "amountDue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_due: Option<AmountDue>,
    #[serde(rename = "discountTotals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_totals: Option<DiscountTotals>,
}

impl SubscriptionChangeResult {
    pub fn builder() -> SubscriptionChangeResultBuilder {
        <SubscriptionChangeResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubscriptionChangeResultBuilder {
    subscription: Option<String>,
    status: Option<String>,
    error: Option<SubscriptionChangeResultError>,
    current_plan: Option<PlanSnapshot>,
    proposed_plan: Option<PlanSnapshot>,
    amount_due: Option<AmountDue>,
    discount_totals: Option<DiscountTotals>,
}

impl SubscriptionChangeResultBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn error(mut self, value: SubscriptionChangeResultError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn current_plan(mut self, value: PlanSnapshot) -> Self {
        self.current_plan = Some(value);
        self
    }

    pub fn proposed_plan(mut self, value: PlanSnapshot) -> Self {
        self.proposed_plan = Some(value);
        self
    }

    pub fn amount_due(mut self, value: AmountDue) -> Self {
        self.amount_due = Some(value);
        self
    }

    pub fn discount_totals(mut self, value: DiscountTotals) -> Self {
        self.discount_totals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubscriptionChangeResult`].
    pub fn build(self) -> Result<SubscriptionChangeResult, BuildError> {
        Ok(SubscriptionChangeResult {
            subscription: self.subscription,
            status: self.status,
            error: self.error,
            current_plan: self.current_plan,
            proposed_plan: self.proposed_plan,
            amount_due: self.amount_due,
            discount_totals: self.discount_totals,
        })
    }
}
