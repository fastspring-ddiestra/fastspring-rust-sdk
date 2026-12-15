pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostRevenueSyncResponseReportItem {
    /// Name of the coupon applied on a given transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon: Option<String>,
    /// Name of the business as registered with FastSpring.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// The country name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_name: Option<String>,
    /// The country code in 2-letter ISO format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_iso: Option<String>,
    /// Indicates if a transaction has been returned. `true` if the transaction was returned, `false` otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_true_false: Option<bool>,
}

impl PostRevenueSyncResponseReportItem {
    pub fn builder() -> PostRevenueSyncResponseReportItemBuilder {
        <PostRevenueSyncResponseReportItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostRevenueSyncResponseReportItemBuilder {
    coupon: Option<String>,
    company_name: Option<String>,
    country_name: Option<String>,
    country_iso: Option<String>,
    return_true_false: Option<bool>,
}

impl PostRevenueSyncResponseReportItemBuilder {
    pub fn coupon(mut self, value: impl Into<String>) -> Self {
        self.coupon = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn country_name(mut self, value: impl Into<String>) -> Self {
        self.country_name = Some(value.into());
        self
    }

    pub fn country_iso(mut self, value: impl Into<String>) -> Self {
        self.country_iso = Some(value.into());
        self
    }

    pub fn return_true_false(mut self, value: bool) -> Self {
        self.return_true_false = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostRevenueSyncResponseReportItem`].
    pub fn build(self) -> Result<PostRevenueSyncResponseReportItem, BuildError> {
        Ok(PostRevenueSyncResponseReportItem {
            coupon: self.coupon,
            company_name: self.company_name,
            country_name: self.country_name,
            country_iso: self.country_iso,
            return_true_false: self.return_true_false,
        })
    }
}
