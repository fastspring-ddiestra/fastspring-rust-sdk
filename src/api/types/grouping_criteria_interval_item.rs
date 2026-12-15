pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GroupingCriteriaIntervalItem {
    /// The interval unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The interval length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<i64>,
}

impl GroupingCriteriaIntervalItem {
    pub fn builder() -> GroupingCriteriaIntervalItemBuilder {
        <GroupingCriteriaIntervalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GroupingCriteriaIntervalItemBuilder {
    unit: Option<String>,
    length: Option<i64>,
}

impl GroupingCriteriaIntervalItemBuilder {
    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    pub fn length(mut self, value: i64) -> Self {
        self.length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GroupingCriteriaIntervalItem`].
    pub fn build(self) -> Result<GroupingCriteriaIntervalItem, BuildError> {
        Ok(GroupingCriteriaIntervalItem {
            unit: self.unit,
            length: self.length,
        })
    }
}
