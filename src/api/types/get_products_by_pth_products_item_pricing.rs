pub use crate::prelude::*;

/// Pricing details for the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetProductsByPthProductsItemPricing {
    /// The trial period for the product, in days. Only needed if you are creating a subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial: Option<i64>,
    /// The billing interval for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<GetProductsByPthProductsItemPricingInterval>,
    /// Length of the billing interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// The number of subscription rebill periods.
    #[serde(rename = "intervalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<i64>,
    /// Defines the behavior for the quantity of the product, such as whether it's allowed to be purchased in different quantities.
    #[serde(rename = "quantityBehavior")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_behavior: Option<GetProductsByPthProductsItemPricingQuantityBehavior>,
    /// The default quantity of the product, such as 1 if no other quantity is specified.
    #[serde(rename = "quantityDefault")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_default: Option<i64>,
    /// The price for the product in different currencies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<GetProductsByPthProductsItemPricingPrice>,
    /// Defines the discount applied when a minimum order quantity is reached, either as a percentage off or a fixed amount off.
    ///
    /// | Input Format                                 | Description                                                                                                                                | Example                             |
    /// |----------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------|
    /// | `<quantity>: <discount>`                     | Percentage discount. If `<quantity>` units are purchased, a `<discount>`% discount is applied.                                             | `10: 25`                            |
    /// | `<quantity>: {<currency>: <amount>, ...}`    | Fixed amount discount. If `<quantity>` units are purchased, the discount is a fixed `<amount>` off in the specified currency.               | `10: {USD: 25.00, EUR: 15}`          |
    ///
    /// **Note:** Mixed discount types (combining percentage and fixed amounts for the same quantity) are not supported.
    #[serde(rename = "quantityDiscounts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_discounts:
        Option<HashMap<String, GetProductsByPthProductsItemPricingQuantityDiscountsValue>>,
    /// Whether date limits for the product pricing are enabled.
    #[serde(rename = "dateLimitsEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_limits_enabled: Option<bool>,
    /// One-time setup fee details.
    #[serde(rename = "setupFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_fee: Option<GetProductsByPthProductsItemPricingSetupFee>,
    /// Reminder notification settings.
    #[serde(rename = "reminderNotification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder_notification: Option<GetProductsByPthProductsItemPricingReminderNotification>,
    /// Overdue notification settings.
    #[serde(rename = "overdueNotification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdue_notification: Option<GetProductsByPthProductsItemPricingOverdueNotification>,
    /// Cancellation details for the product pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation: Option<GetProductsByPthProductsItemPricingCancellation>,
}

impl GetProductsByPthProductsItemPricing {
    pub fn builder() -> GetProductsByPthProductsItemPricingBuilder {
        <GetProductsByPthProductsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetProductsByPthProductsItemPricingBuilder {
    trial: Option<i64>,
    interval: Option<GetProductsByPthProductsItemPricingInterval>,
    interval_length: Option<i64>,
    interval_count: Option<i64>,
    quantity_behavior: Option<GetProductsByPthProductsItemPricingQuantityBehavior>,
    quantity_default: Option<i64>,
    price: Option<GetProductsByPthProductsItemPricingPrice>,
    quantity_discounts:
        Option<HashMap<String, GetProductsByPthProductsItemPricingQuantityDiscountsValue>>,
    date_limits_enabled: Option<bool>,
    setup_fee: Option<GetProductsByPthProductsItemPricingSetupFee>,
    reminder_notification: Option<GetProductsByPthProductsItemPricingReminderNotification>,
    overdue_notification: Option<GetProductsByPthProductsItemPricingOverdueNotification>,
    cancellation: Option<GetProductsByPthProductsItemPricingCancellation>,
}

impl GetProductsByPthProductsItemPricingBuilder {
    pub fn trial(mut self, value: i64) -> Self {
        self.trial = Some(value);
        self
    }

    pub fn interval(mut self, value: GetProductsByPthProductsItemPricingInterval) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn interval_count(mut self, value: i64) -> Self {
        self.interval_count = Some(value);
        self
    }

    pub fn quantity_behavior(
        mut self,
        value: GetProductsByPthProductsItemPricingQuantityBehavior,
    ) -> Self {
        self.quantity_behavior = Some(value);
        self
    }

    pub fn quantity_default(mut self, value: i64) -> Self {
        self.quantity_default = Some(value);
        self
    }

    pub fn price(mut self, value: GetProductsByPthProductsItemPricingPrice) -> Self {
        self.price = Some(value);
        self
    }

    pub fn quantity_discounts(
        mut self,
        value: HashMap<String, GetProductsByPthProductsItemPricingQuantityDiscountsValue>,
    ) -> Self {
        self.quantity_discounts = Some(value);
        self
    }

    pub fn date_limits_enabled(mut self, value: bool) -> Self {
        self.date_limits_enabled = Some(value);
        self
    }

    pub fn setup_fee(mut self, value: GetProductsByPthProductsItemPricingSetupFee) -> Self {
        self.setup_fee = Some(value);
        self
    }

    pub fn reminder_notification(
        mut self,
        value: GetProductsByPthProductsItemPricingReminderNotification,
    ) -> Self {
        self.reminder_notification = Some(value);
        self
    }

    pub fn overdue_notification(
        mut self,
        value: GetProductsByPthProductsItemPricingOverdueNotification,
    ) -> Self {
        self.overdue_notification = Some(value);
        self
    }

    pub fn cancellation(mut self, value: GetProductsByPthProductsItemPricingCancellation) -> Self {
        self.cancellation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetProductsByPthProductsItemPricing`].
    pub fn build(self) -> Result<GetProductsByPthProductsItemPricing, BuildError> {
        Ok(GetProductsByPthProductsItemPricing {
            trial: self.trial,
            interval: self.interval,
            interval_length: self.interval_length,
            interval_count: self.interval_count,
            quantity_behavior: self.quantity_behavior,
            quantity_default: self.quantity_default,
            price: self.price,
            quantity_discounts: self.quantity_discounts,
            date_limits_enabled: self.date_limits_enabled,
            setup_fee: self.setup_fee,
            reminder_notification: self.reminder_notification,
            overdue_notification: self.overdue_notification,
            cancellation: self.cancellation,
        })
    }
}
