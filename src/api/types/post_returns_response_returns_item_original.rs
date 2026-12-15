pub use crate::prelude::*;

/// Original order details associated with the return.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostReturnsResponseReturnsItemOriginal {
    /// Unique identifier for the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Order identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    /// Reference code for the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Account identifier associated with the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Currency of the original order amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Currency in which the payout was made for the original order.
    #[serde(rename = "payoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_currency: Option<String>,
    /// Total amount of the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
    /// Formatted display of the total amount of the original order.
    #[serde(rename = "totalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_display: Option<String>,
    /// Total amount in payout currency of the original order.
    #[serde(rename = "totalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_in_payout_currency: Option<f64>,
    /// Formatted display of the total amount in payout currency of the original order.
    #[serde(rename = "totalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_in_payout_currency_display: Option<String>,
    /// Tax amount on the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// Formatted display of the tax amount on the original order.
    #[serde(rename = "taxDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_display: Option<String>,
    /// Tax amount in payout currency for the original order.
    #[serde(rename = "taxInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax_in_payout_currency: Option<f64>,
    /// Formatted display of the tax amount in payout currency for the original order.
    #[serde(rename = "taxInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_in_payout_currency_display: Option<String>,
    /// Subtotal amount of the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// Formatted display of the subtotal amount of the original order.
    #[serde(rename = "subtotalDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_display: Option<String>,
    /// Subtotal amount in payout currency of the original order.
    #[serde(rename = "subtotalInPayoutCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal_in_payout_currency: Option<f64>,
    /// Formatted display of the subtotal amount in payout currency of the original order.
    #[serde(rename = "subtotalInPayoutCurrencyDisplay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal_in_payout_currency_display: Option<String>,
    /// List of notes associated with the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<String>>,
    /// Tags associated with the original order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<HashMap<String, String>>,
}

impl PostReturnsResponseReturnsItemOriginal {
    pub fn builder() -> PostReturnsResponseReturnsItemOriginalBuilder {
        <PostReturnsResponseReturnsItemOriginalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostReturnsResponseReturnsItemOriginalBuilder {
    id: Option<String>,
    order: Option<String>,
    reference: Option<String>,
    account: Option<String>,
    currency: Option<String>,
    payout_currency: Option<String>,
    total: Option<f64>,
    total_display: Option<String>,
    total_in_payout_currency: Option<f64>,
    total_in_payout_currency_display: Option<String>,
    tax: Option<f64>,
    tax_display: Option<String>,
    tax_in_payout_currency: Option<f64>,
    tax_in_payout_currency_display: Option<String>,
    subtotal: Option<f64>,
    subtotal_display: Option<String>,
    subtotal_in_payout_currency: Option<f64>,
    subtotal_in_payout_currency_display: Option<String>,
    notes: Option<Vec<String>>,
    tags: Option<HashMap<String, String>>,
}

impl PostReturnsResponseReturnsItemOriginalBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn order(mut self, value: impl Into<String>) -> Self {
        self.order = Some(value.into());
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn payout_currency(mut self, value: impl Into<String>) -> Self {
        self.payout_currency = Some(value.into());
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn total_display(mut self, value: impl Into<String>) -> Self {
        self.total_display = Some(value.into());
        self
    }

    pub fn total_in_payout_currency(mut self, value: f64) -> Self {
        self.total_in_payout_currency = Some(value);
        self
    }

    pub fn total_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.total_in_payout_currency_display = Some(value.into());
        self
    }

    pub fn tax(mut self, value: f64) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn tax_display(mut self, value: impl Into<String>) -> Self {
        self.tax_display = Some(value.into());
        self
    }

    pub fn tax_in_payout_currency(mut self, value: f64) -> Self {
        self.tax_in_payout_currency = Some(value);
        self
    }

    pub fn tax_in_payout_currency_display(mut self, value: impl Into<String>) -> Self {
        self.tax_in_payout_currency_display = Some(value.into());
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

    pub fn notes(mut self, value: Vec<String>) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn tags(mut self, value: HashMap<String, String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostReturnsResponseReturnsItemOriginal`].
    pub fn build(self) -> Result<PostReturnsResponseReturnsItemOriginal, BuildError> {
        Ok(PostReturnsResponseReturnsItemOriginal {
            id: self.id,
            order: self.order,
            reference: self.reference,
            account: self.account,
            currency: self.currency,
            payout_currency: self.payout_currency,
            total: self.total,
            total_display: self.total_display,
            total_in_payout_currency: self.total_in_payout_currency,
            total_in_payout_currency_display: self.total_in_payout_currency_display,
            tax: self.tax,
            tax_display: self.tax_display,
            tax_in_payout_currency: self.tax_in_payout_currency,
            tax_in_payout_currency_display: self.tax_in_payout_currency_display,
            subtotal: self.subtotal,
            subtotal_display: self.subtotal_display,
            subtotal_in_payout_currency: self.subtotal_in_payout_currency,
            subtotal_in_payout_currency_display: self.subtotal_in_payout_currency_display,
            notes: self.notes,
            tags: self.tags,
        })
    }
}
