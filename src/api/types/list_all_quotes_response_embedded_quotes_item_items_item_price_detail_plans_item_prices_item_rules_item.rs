pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem {
    /// Name of the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Reason for applying this rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Currency determined by the rule.
    #[serde(rename = "outputCurrency")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_currency: Option<String>,
    /// Indicates if a trial was factored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial: Option<String>,
    /// Display of the final price after the rule.
    #[serde(rename = "endPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_price: Option<String>,
    /// Pricing model (e.g., "PER_UNIT").
    #[serde(rename = "priceModel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_model: Option<String>,
    /// Display of the price before the rule.
    #[serde(rename = "startPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_price: Option<String>,
    /// Brief explanation of the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Operation performed by the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// Secondary operation detail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation2: Option<String>,
    /// NET or GROSS tax mode indicated by the rule.
    #[serde(rename = "taxMode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_mode: Option<String>,
    /// Tax rate used by the rule.
    #[serde(rename = "taxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_rate: Option<String>,
    /// Whether the item is tax exempt.
    #[serde(rename = "taxExempt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_exempt: Option<String>,
    /// Unit price in the context of this rule.
    #[serde(rename = "unitPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<String>,
    /// Unit total used by the rule.
    #[serde(rename = "unitTotal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_total: Option<String>,
    /// Effective tax rate after the rule.
    #[serde(rename = "effectiveTaxRate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_tax_rate: Option<String>,
    /// Quantity used by the rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<String>,
    /// Rounding amount for net unit price with tax.
    #[serde(rename = "withTaxNetUnitRoundAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_tax_net_unit_round_amount: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItemBuilder{
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItemBuilder
{
    name: Option<String>,
    reason: Option<String>,
    output_currency: Option<String>,
    trial: Option<String>,
    end_price: Option<String>,
    price_model: Option<String>,
    start_price: Option<String>,
    description: Option<String>,
    operation: Option<String>,
    operation2: Option<String>,
    tax_mode: Option<String>,
    tax_rate: Option<String>,
    tax_exempt: Option<String>,
    unit_price: Option<String>,
    unit_total: Option<String>,
    effective_tax_rate: Option<String>,
    quantity: Option<String>,
    with_tax_net_unit_round_amount: Option<String>,
}

impl
    ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItemBuilder
{
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn output_currency(mut self, value: impl Into<String>) -> Self {
        self.output_currency = Some(value.into());
        self
    }

    pub fn trial(mut self, value: impl Into<String>) -> Self {
        self.trial = Some(value.into());
        self
    }

    pub fn end_price(mut self, value: impl Into<String>) -> Self {
        self.end_price = Some(value.into());
        self
    }

    pub fn price_model(mut self, value: impl Into<String>) -> Self {
        self.price_model = Some(value.into());
        self
    }

    pub fn start_price(mut self, value: impl Into<String>) -> Self {
        self.start_price = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn operation(mut self, value: impl Into<String>) -> Self {
        self.operation = Some(value.into());
        self
    }

    pub fn operation2(mut self, value: impl Into<String>) -> Self {
        self.operation2 = Some(value.into());
        self
    }

    pub fn tax_mode(mut self, value: impl Into<String>) -> Self {
        self.tax_mode = Some(value.into());
        self
    }

    pub fn tax_rate(mut self, value: impl Into<String>) -> Self {
        self.tax_rate = Some(value.into());
        self
    }

    pub fn tax_exempt(mut self, value: impl Into<String>) -> Self {
        self.tax_exempt = Some(value.into());
        self
    }

    pub fn unit_price(mut self, value: impl Into<String>) -> Self {
        self.unit_price = Some(value.into());
        self
    }

    pub fn unit_total(mut self, value: impl Into<String>) -> Self {
        self.unit_total = Some(value.into());
        self
    }

    pub fn effective_tax_rate(mut self, value: impl Into<String>) -> Self {
        self.effective_tax_rate = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: impl Into<String>) -> Self {
        self.quantity = Some(value.into());
        self
    }

    pub fn with_tax_net_unit_round_amount(mut self, value: impl Into<String>) -> Self {
        self.with_tax_net_unit_round_amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem`].
    pub fn build(
        self,
    ) -> Result<
        ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem,
        BuildError,
    > {
        Ok(ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItemRulesItem {
            name: self.name,
            reason: self.reason,
            output_currency: self.output_currency,
            trial: self.trial,
            end_price: self.end_price,
            price_model: self.price_model,
            start_price: self.start_price,
            description: self.description,
            operation: self.operation,
            operation2: self.operation2,
            tax_mode: self.tax_mode,
            tax_rate: self.tax_rate,
            tax_exempt: self.tax_exempt,
            unit_price: self.unit_price,
            unit_total: self.unit_total,
            effective_tax_rate: self.effective_tax_rate,
            quantity: self.quantity,
            with_tax_net_unit_round_amount: self.with_tax_net_unit_round_amount,
        })
    }
}
