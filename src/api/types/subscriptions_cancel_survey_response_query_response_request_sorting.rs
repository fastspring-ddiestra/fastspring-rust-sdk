pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryResponseRequestSorting {
    /// Field to sort by. Options include:
    /// - `creationTime`: Time the survey was submitted
    /// - `reasonId`: Cancel reason ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<QueryResponseRequestSortingField>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<QueryResponseRequestSortingOrder>,
}

impl QueryResponseRequestSorting {
    pub fn builder() -> QueryResponseRequestSortingBuilder {
        <QueryResponseRequestSortingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryResponseRequestSortingBuilder {
    field: Option<QueryResponseRequestSortingField>,
    order: Option<QueryResponseRequestSortingOrder>,
}

impl QueryResponseRequestSortingBuilder {
    pub fn field(mut self, value: QueryResponseRequestSortingField) -> Self {
        self.field = Some(value);
        self
    }

    pub fn order(mut self, value: QueryResponseRequestSortingOrder) -> Self {
        self.order = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryResponseRequestSorting`].
    pub fn build(self) -> Result<QueryResponseRequestSorting, BuildError> {
        Ok(QueryResponseRequestSorting {
            field: self.field,
            order: self.order,
        })
    }
}
