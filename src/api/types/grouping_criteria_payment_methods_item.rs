pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GroupingCriteriaPaymentMethodsItem {
    /// Payment method type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Display string for the payment method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ending: Option<String>,
}

impl GroupingCriteriaPaymentMethodsItem {
    pub fn builder() -> GroupingCriteriaPaymentMethodsItemBuilder {
        <GroupingCriteriaPaymentMethodsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GroupingCriteriaPaymentMethodsItemBuilder {
    r#type: Option<String>,
    ending: Option<String>,
}

impl GroupingCriteriaPaymentMethodsItemBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn ending(mut self, value: impl Into<String>) -> Self {
        self.ending = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GroupingCriteriaPaymentMethodsItem`].
    pub fn build(self) -> Result<GroupingCriteriaPaymentMethodsItem, BuildError> {
        Ok(GroupingCriteriaPaymentMethodsItem {
            r#type: self.r#type,
            ending: self.ending,
        })
    }
}
