pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateSubscriptionsRequest {
    /// Unique identifier for the subscription.
    #[serde(default)]
    pub subscription: String,
    /// Product identifier for the subscription change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Quantity of the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// Pricing details for the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<EstimateSubscriptionsRequestPricing>,
    /// List of add-ons included in the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addons: Option<Vec<EstimateSubscriptionsRequestAddonsItem>>,
    /// Indicates whether the subscription change should be prorated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorate: Option<bool>,
    /// Array of coupon codes to be applied to the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupons: Option<Vec<String>>,
}

impl EstimateSubscriptionsRequest {
    pub fn builder() -> EstimateSubscriptionsRequestBuilder {
        <EstimateSubscriptionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateSubscriptionsRequestBuilder {
    subscription: Option<String>,
    product: Option<String>,
    quantity: Option<i64>,
    pricing: Option<EstimateSubscriptionsRequestPricing>,
    addons: Option<Vec<EstimateSubscriptionsRequestAddonsItem>>,
    prorate: Option<bool>,
    coupons: Option<Vec<String>>,
}

impl EstimateSubscriptionsRequestBuilder {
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

    pub fn pricing(mut self, value: EstimateSubscriptionsRequestPricing) -> Self {
        self.pricing = Some(value);
        self
    }

    pub fn addons(mut self, value: Vec<EstimateSubscriptionsRequestAddonsItem>) -> Self {
        self.addons = Some(value);
        self
    }

    pub fn prorate(mut self, value: bool) -> Self {
        self.prorate = Some(value);
        self
    }

    pub fn coupons(mut self, value: Vec<String>) -> Self {
        self.coupons = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateSubscriptionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`subscription`](EstimateSubscriptionsRequestBuilder::subscription)
    pub fn build(self) -> Result<EstimateSubscriptionsRequest, BuildError> {
        Ok(EstimateSubscriptionsRequest {
            subscription: self
                .subscription
                .ok_or_else(|| BuildError::missing_field("subscription"))?,
            product: self.product,
            quantity: self.quantity,
            pricing: self.pricing,
            addons: self.addons,
            prorate: self.prorate,
            coupons: self.coupons,
        })
    }
}
