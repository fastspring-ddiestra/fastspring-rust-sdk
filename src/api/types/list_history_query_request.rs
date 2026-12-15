pub use crate::prelude::*;

/// Query parameters for listHistory
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListHistoryQueryRequest {
    /// Specify the item type to filter results. Valid values include `base_plan` and `add_on`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ListHistorySubscriptionsRequestScope>,
    /// Specify the sort order of the results. Valid values include `increasing` and `decreasing`. The default value is `decreasing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<ListHistorySubscriptionsRequestOrder>,
}

impl ListHistoryQueryRequest {
    pub fn builder() -> ListHistoryQueryRequestBuilder {
        <ListHistoryQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListHistoryQueryRequestBuilder {
    scope: Option<ListHistorySubscriptionsRequestScope>,
    order: Option<ListHistorySubscriptionsRequestOrder>,
}

impl ListHistoryQueryRequestBuilder {
    pub fn scope(mut self, value: ListHistorySubscriptionsRequestScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn order(mut self, value: ListHistorySubscriptionsRequestOrder) -> Self {
        self.order = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListHistoryQueryRequest`].
    pub fn build(self) -> Result<ListHistoryQueryRequest, BuildError> {
        Ok(ListHistoryQueryRequest {
            scope: self.scope,
            order: self.order,
        })
    }
}
