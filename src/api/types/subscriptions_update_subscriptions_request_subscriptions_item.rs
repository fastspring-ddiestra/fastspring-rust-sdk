pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSubscriptionsRequestSubscriptionsItem {
    /// Unique identifier for the subscription.
    #[serde(default)]
    pub subscription: String,
    /// Catalog product path of the new subscription product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product or add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// The next charge date for the subscription (UTC format or epoch time in milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub next: Option<DateTime<FixedOffset>>,
    /// The end date for the subscription (YYYY-MM-DD format) or 0 for indefinite renewal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Indicates whether the end date is explicitly set.
    #[serde(rename = "isEndDateSet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_end_date_set: Option<bool>,
    /// Array of coupon codes applied to the subscription. Pass an empty array to remove coupons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupons: Option<Vec<String>>,
    /// List of add-on products to add, update, or remove for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<UpdateSubscriptionsRequestSubscriptionsItemAddonsItem>>,
    /// Pricing and discount details for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<UpdateSubscriptionsRequestSubscriptionsItemPricing>,
    /// If true, changes the subscription to manual renewal.
    #[serde(rename = "manualRenew")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_renew: Option<bool>,
    /// Tax exemption ID to add or update for the subscription.
    #[serde(rename = "taxExemptId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exempt_id: Option<String>,
    /// Set to null to resume a canceled subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation: Option<String>,
    /// If true, calculates prorated charges or credits based on changes made. Any refunds are applied as a credit to the remaining period.
    ///
    /// The `prorate` parameter is not supported when updating the next charge date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorate: Option<bool>,
    /// If true, returns a preview of prorated charges and credits without committing the changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<bool>,
    /// Number of remaining billing periods for the subscription. Set to null for indefinite renewal.
    #[serde(rename = "remainingPeriods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_periods: Option<i64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItem {
    pub fn builder() -> UpdateSubscriptionsRequestSubscriptionsItemBuilder {
        <UpdateSubscriptionsRequestSubscriptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubscriptionsRequestSubscriptionsItemBuilder {
    subscription: Option<String>,
    product: Option<String>,
    quantity: Option<i64>,
    next: Option<DateTime<FixedOffset>>,
    end: Option<String>,
    is_end_date_set: Option<bool>,
    coupons: Option<Vec<String>>,
    addons: Option<Vec<UpdateSubscriptionsRequestSubscriptionsItemAddonsItem>>,
    pricing: Option<UpdateSubscriptionsRequestSubscriptionsItemPricing>,
    manual_renew: Option<bool>,
    tax_exempt_id: Option<String>,
    deactivation: Option<String>,
    prorate: Option<bool>,
    preview: Option<bool>,
    remaining_periods: Option<i64>,
}

impl UpdateSubscriptionsRequestSubscriptionsItemBuilder {
    pub fn subscription(mut self, value: impl Into<String>) -> Self {
        self.subscription = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn next(mut self, value: DateTime<FixedOffset>) -> Self {
        self.next = Some(value);
        self
    }

    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn is_end_date_set(mut self, value: bool) -> Self {
        self.is_end_date_set = Some(value);
        self
    }

    pub fn coupons(mut self, value: Vec<String>) -> Self {
        self.coupons = Some(value);
        self
    }

    pub fn addons(
        mut self,
        value: Vec<UpdateSubscriptionsRequestSubscriptionsItemAddonsItem>,
    ) -> Self {
        self.addons = Some(value);
        self
    }

    pub fn pricing(mut self, value: UpdateSubscriptionsRequestSubscriptionsItemPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    pub fn manual_renew(mut self, value: bool) -> Self {
        self.manual_renew = Some(value);
        self
    }

    pub fn tax_exempt_id(mut self, value: impl Into<String>) -> Self {
        self.tax_exempt_id = Some(value.into());
        self
    }

    pub fn deactivation(mut self, value: impl Into<String>) -> Self {
        self.deactivation = Some(value.into());
        self
    }

    pub fn prorate(mut self, value: bool) -> Self {
        self.prorate = Some(value);
        self
    }

    pub fn preview(mut self, value: bool) -> Self {
        self.preview = Some(value);
        self
    }

    pub fn remaining_periods(mut self, value: i64) -> Self {
        self.remaining_periods = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubscriptionsRequestSubscriptionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscription`](UpdateSubscriptionsRequestSubscriptionsItemBuilder::subscription)
    pub fn build(self) -> Result<UpdateSubscriptionsRequestSubscriptionsItem, BuildError> {
        Ok(UpdateSubscriptionsRequestSubscriptionsItem {
            subscription: self
                .subscription
                .ok_or_else(|| BuildError::missing_field("subscription"))?,
            product: self.product,
            quantity: self.quantity,
            next: self.next,
            end: self.end,
            is_end_date_set: self.is_end_date_set,
            coupons: self.coupons,
            addons: self.addons,
            pricing: self.pricing,
            manual_renew: self.manual_renew,
            tax_exempt_id: self.tax_exempt_id,
            deactivation: self.deactivation,
            prorate: self.prorate,
            preview: self.preview,
            remaining_periods: self.remaining_periods,
        })
    }
}
