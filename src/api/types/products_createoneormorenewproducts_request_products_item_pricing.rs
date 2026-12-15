pub use crate::prelude::*;

/// Pricing details for the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateoneormorenewproductsRequestProductsItemPricing {
    /// The price for the product in different currencies.
    #[serde(default)]
    pub price: CreateoneormorenewproductsRequestProductsItemPricingPrice,
    /// The trial period for the product, in days. Only needed if you are creating a subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial: Option<i64>,
    /// The billing interval for the product.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<CreateoneormorenewproductsRequestProductsItemPricingInterval>,
    /// Length of the billing interval.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Defines the behavior for the quantity of the product, such as whether it's allowed to be purchased in different quantities.
    #[serde(rename = "quantityBehavior")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_behavior:
        Option<CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior>,
    /// The default quantity for the product, such as 1 if no other quantity is specified.
    #[serde(rename = "quantityDefault")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_default: Option<i64>,
    /// Whether the payment for the product is collected upfront. This field is optional and defaults to `true` if not specified.
    #[serde(rename = "paymentCollected")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_collected: Option<bool>,
    /// Whether the trial is paid. This field is optional and defaults to `false` if not specified.
    #[serde(rename = "paidTrial")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_trial: Option<bool>,
    /// The price for the trial period in different currencies. This is mandatory if `paidTrial` is true.
    #[serde(rename = "trialPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_price: Option<CreateoneormorenewproductsRequestProductsItemPricingTrialPrice>,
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
    pub quantity_discounts: Option<
        HashMap<String, CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue>,
    >,
    /// Reason for the discount in various languages.
    #[serde(rename = "discountReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_reason: Option<CreateoneormorenewproductsRequestProductsItemPricingDiscountReason>,
    /// Duration (in billing intervals) for which the discount applies.
    #[serde(rename = "discountDuration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_duration: Option<i64>,
    /// Reminder notification settings.
    #[serde(rename = "reminderNotification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder_notification:
        Option<CreateoneormorenewproductsRequestProductsItemPricingReminderNotification>,
    /// Overdue notification settings.
    #[serde(rename = "overdueNotification")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdue_notification:
        Option<CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification>,
    /// Cancellation details for the product pricing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancellation: Option<CreateoneormorenewproductsRequestProductsItemPricingCancellation>,
}

impl CreateoneormorenewproductsRequestProductsItemPricing {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemPricingBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingBuilder {
    price: Option<CreateoneormorenewproductsRequestProductsItemPricingPrice>,
    trial: Option<i64>,
    interval: Option<CreateoneormorenewproductsRequestProductsItemPricingInterval>,
    interval_length: Option<i64>,
    quantity_behavior: Option<CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior>,
    quantity_default: Option<i64>,
    payment_collected: Option<bool>,
    paid_trial: Option<bool>,
    trial_price: Option<CreateoneormorenewproductsRequestProductsItemPricingTrialPrice>,
    quantity_discounts: Option<
        HashMap<String, CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue>,
    >,
    discount_reason: Option<CreateoneormorenewproductsRequestProductsItemPricingDiscountReason>,
    discount_duration: Option<i64>,
    reminder_notification:
        Option<CreateoneormorenewproductsRequestProductsItemPricingReminderNotification>,
    overdue_notification:
        Option<CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification>,
    cancellation: Option<CreateoneormorenewproductsRequestProductsItemPricingCancellation>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingBuilder {
    pub fn price(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingPrice,
    ) -> Self {
        self.price = Some(value);
        self
    }

    pub fn trial(mut self, value: i64) -> Self {
        self.trial = Some(value);
        self
    }

    pub fn interval(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingInterval,
    ) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn quantity_behavior(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior,
    ) -> Self {
        self.quantity_behavior = Some(value);
        self
    }

    pub fn quantity_default(mut self, value: i64) -> Self {
        self.quantity_default = Some(value);
        self
    }

    pub fn payment_collected(mut self, value: bool) -> Self {
        self.payment_collected = Some(value);
        self
    }

    pub fn paid_trial(mut self, value: bool) -> Self {
        self.paid_trial = Some(value);
        self
    }

    pub fn trial_price(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingTrialPrice,
    ) -> Self {
        self.trial_price = Some(value);
        self
    }

    pub fn quantity_discounts(
        mut self,
        value: HashMap<
            String,
            CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue,
        >,
    ) -> Self {
        self.quantity_discounts = Some(value);
        self
    }

    pub fn discount_reason(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingDiscountReason,
    ) -> Self {
        self.discount_reason = Some(value);
        self
    }

    pub fn discount_duration(mut self, value: i64) -> Self {
        self.discount_duration = Some(value);
        self
    }

    pub fn reminder_notification(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingReminderNotification,
    ) -> Self {
        self.reminder_notification = Some(value);
        self
    }

    pub fn overdue_notification(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingOverdueNotification,
    ) -> Self {
        self.overdue_notification = Some(value);
        self
    }

    pub fn cancellation(
        mut self,
        value: CreateoneormorenewproductsRequestProductsItemPricingCancellation,
    ) -> Self {
        self.cancellation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricing`].
    /// This method will fail if any of the following fields are not set:
    /// - [`price`](CreateoneormorenewproductsRequestProductsItemPricingBuilder::price)
    pub fn build(self) -> Result<CreateoneormorenewproductsRequestProductsItemPricing, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemPricing {
            price: self
                .price
                .ok_or_else(|| BuildError::missing_field("price"))?,
            trial: self.trial,
            interval: self.interval,
            interval_length: self.interval_length,
            quantity_behavior: self.quantity_behavior,
            quantity_default: self.quantity_default,
            payment_collected: self.payment_collected,
            paid_trial: self.paid_trial,
            trial_price: self.trial_price,
            quantity_discounts: self.quantity_discounts,
            discount_reason: self.discount_reason,
            discount_duration: self.discount_duration,
            reminder_notification: self.reminder_notification,
            overdue_notification: self.overdue_notification,
            cancellation: self.cancellation,
        })
    }
}
