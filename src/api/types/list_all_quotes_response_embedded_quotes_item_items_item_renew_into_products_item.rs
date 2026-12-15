pub use crate::prelude::*;

/// Details of the product that this item renews into.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem {
    /// Product ID into which the item renews.
    #[serde(rename = "renewIntoProductId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_product_id: Option<String>,
    /// Path or identifier for the renewing product.
    #[serde(rename = "renewIntoPath")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_path: Option<String>,
    /// Price for the renewing product.
    #[serde(rename = "renewIntoPrice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub renew_into_price: Option<f64>,
    /// Period for the renewing product (e.g., Weekly, Monthly).
    #[serde(rename = "renewIntoPeriod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_period: Option<String>,
    /// Level or tier for the renewal.
    #[serde(rename = "renewIntoLevel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_level: Option<i64>,
    /// Interval count for the renewal (e.g., "2" months).
    #[serde(rename = "renewIntoIntervalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_interval_count: Option<String>,
    /// Upcoming product name or handle after renewal.
    #[serde(rename = "renewIntoUpcomingProduct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renew_into_upcoming_product: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem {
    pub fn builder() -> ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItemBuilder
    {
        <ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItemBuilder {
    renew_into_product_id: Option<String>,
    renew_into_path: Option<String>,
    renew_into_price: Option<f64>,
    renew_into_period: Option<String>,
    renew_into_level: Option<i64>,
    renew_into_interval_count: Option<String>,
    renew_into_upcoming_product: Option<String>,
}

impl ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItemBuilder {
    pub fn renew_into_product_id(mut self, value: impl Into<String>) -> Self {
        self.renew_into_product_id = Some(value.into());
        self
    }

    pub fn renew_into_path(mut self, value: impl Into<String>) -> Self {
        self.renew_into_path = Some(value.into());
        self
    }

    pub fn renew_into_price(mut self, value: f64) -> Self {
        self.renew_into_price = Some(value);
        self
    }

    pub fn renew_into_period(mut self, value: impl Into<String>) -> Self {
        self.renew_into_period = Some(value.into());
        self
    }

    pub fn renew_into_level(mut self, value: i64) -> Self {
        self.renew_into_level = Some(value);
        self
    }

    pub fn renew_into_interval_count(mut self, value: impl Into<String>) -> Self {
        self.renew_into_interval_count = Some(value.into());
        self
    }

    pub fn renew_into_upcoming_product(mut self, value: impl Into<String>) -> Self {
        self.renew_into_upcoming_product = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem`].
    pub fn build(
        self,
    ) -> Result<ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem, BuildError>
    {
        Ok(
            ListAllQuotesResponseEmbeddedQuotesItemItemsItemRenewIntoProductsItem {
                renew_into_product_id: self.renew_into_product_id,
                renew_into_path: self.renew_into_path,
                renew_into_price: self.renew_into_price,
                renew_into_period: self.renew_into_period,
                renew_into_level: self.renew_into_level,
                renew_into_interval_count: self.renew_into_interval_count,
                renew_into_upcoming_product: self.renew_into_upcoming_product,
            },
        )
    }
}
