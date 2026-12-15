pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryResponseRequestPagination {
    /// Max number of records to return per page.
    #[serde(default)]
    pub limit: i64,
    /// Number of records to skip before returning results.
    #[serde(default)]
    pub offset: i64,
}

impl QueryResponseRequestPagination {
    pub fn builder() -> QueryResponseRequestPaginationBuilder {
        <QueryResponseRequestPaginationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryResponseRequestPaginationBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
}

impl QueryResponseRequestPaginationBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryResponseRequestPagination`].
    /// This method will fail if any of the following fields are not set:
    /// - [`limit`](QueryResponseRequestPaginationBuilder::limit)
    /// - [`offset`](QueryResponseRequestPaginationBuilder::offset)
    pub fn build(self) -> Result<QueryResponseRequestPagination, BuildError> {
        Ok(QueryResponseRequestPagination {
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            offset: self
                .offset
                .ok_or_else(|| BuildError::missing_field("offset"))?,
        })
    }
}
