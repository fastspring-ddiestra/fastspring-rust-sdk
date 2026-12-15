pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QuoteItemsItemPriceDetailPlansItem {
    /// Plan's product path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Interval name (e.g., month, year).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Number of intervals per billing cycle.
    #[serde(rename = "intervalLength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_length: Option<i64>,
    /// Detailed price lines for each plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prices: Option<Vec<QuoteItemsItemPriceDetailPlansItemPricesItem>>,
}

impl QuoteItemsItemPriceDetailPlansItem {
    pub fn builder() -> QuoteItemsItemPriceDetailPlansItemBuilder {
        <QuoteItemsItemPriceDetailPlansItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteItemsItemPriceDetailPlansItemBuilder {
    path: Option<String>,
    interval: Option<String>,
    interval_length: Option<i64>,
    prices: Option<Vec<QuoteItemsItemPriceDetailPlansItemPricesItem>>,
}

impl QuoteItemsItemPriceDetailPlansItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn interval(mut self, value: impl Into<String>) -> Self {
        self.interval = Some(value.into());
        self
    }

    pub fn interval_length(mut self, value: i64) -> Self {
        self.interval_length = Some(value);
        self
    }

    pub fn prices(mut self, value: Vec<QuoteItemsItemPriceDetailPlansItemPricesItem>) -> Self {
        self.prices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuoteItemsItemPriceDetailPlansItem`].
    pub fn build(self) -> Result<QuoteItemsItemPriceDetailPlansItem, BuildError> {
        Ok(QuoteItemsItemPriceDetailPlansItem {
            path: self.path,
            interval: self.interval,
            interval_length: self.interval_length,
            prices: self.prices,
        })
    }
}
