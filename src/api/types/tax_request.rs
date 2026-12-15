pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TaxRequest {
    /// Page number for paginated results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum number of items across all groups to include per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// One or more country/currency groups to evaluate in a single call.
    #[serde(default)]
    pub groups: Vec<TaxGroup>,
}

impl TaxRequest {
    pub fn builder() -> TaxRequestBuilder {
        <TaxRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaxRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    groups: Option<Vec<TaxGroup>>,
}

impl TaxRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn groups(mut self, value: Vec<TaxGroup>) -> Self {
        self.groups = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaxRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`groups`](TaxRequestBuilder::groups)
    pub fn build(self) -> Result<TaxRequest, BuildError> {
        Ok(TaxRequest {
            page: self.page,
            limit: self.limit,
            groups: self
                .groups
                .ok_or_else(|| BuildError::missing_field("groups"))?,
        })
    }
}
