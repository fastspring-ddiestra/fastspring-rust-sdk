pub use crate::prelude::*;

/// Nested object representing the group data in a Create response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CoTermGroupObject {
    /// Unique identifier for the co-term group.
    #[serde(rename = "coTermGroupId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co_term_group_id: Option<String>,
    /// Display name of the group.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// List of criteria used to validate the group.
    #[serde(rename = "groupingCriteria")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grouping_criteria: Option<Vec<GroupingCriteria>>,
    /// List of subscriptions in the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<CoTermGroupObjectSubscriptionsItem>>,
}

impl CoTermGroupObject {
    pub fn builder() -> CoTermGroupObjectBuilder {
        <CoTermGroupObjectBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CoTermGroupObjectBuilder {
    co_term_group_id: Option<String>,
    display_name: Option<String>,
    grouping_criteria: Option<Vec<GroupingCriteria>>,
    subscriptions: Option<Vec<CoTermGroupObjectSubscriptionsItem>>,
}

impl CoTermGroupObjectBuilder {
    pub fn co_term_group_id(mut self, value: impl Into<String>) -> Self {
        self.co_term_group_id = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn grouping_criteria(mut self, value: Vec<GroupingCriteria>) -> Self {
        self.grouping_criteria = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<CoTermGroupObjectSubscriptionsItem>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CoTermGroupObject`].
    pub fn build(self) -> Result<CoTermGroupObject, BuildError> {
        Ok(CoTermGroupObject {
            co_term_group_id: self.co_term_group_id,
            display_name: self.display_name,
            grouping_criteria: self.grouping_criteria,
            subscriptions: self.subscriptions,
        })
    }
}
