pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem {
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
    pub prices:
        Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemBuilder
    {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemBuilder {
    path: Option<String>,
    interval: Option<String>,
    interval_length: Option<i64>,
    prices:
        Option<Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem>>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemBuilder {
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

    pub fn prices(
        mut self,
        value: Vec<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItemPricesItem>,
    ) -> Self {
        self.prices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem, BuildError>
    {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemPriceDetailPlansItem {
                path: self.path,
                interval: self.interval,
                interval_length: self.interval_length,
                prices: self.prices,
            },
        )
    }
}
