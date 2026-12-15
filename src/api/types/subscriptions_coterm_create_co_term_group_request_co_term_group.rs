pub use crate::prelude::*;

/// Container for the group details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCoTermGroupRequestCoTermGroup {
    /// A human-readable name for the group.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// List of Subscription IDs to include in the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<String>>,
}

impl CreateCoTermGroupRequestCoTermGroup {
    pub fn builder() -> CreateCoTermGroupRequestCoTermGroupBuilder {
        <CreateCoTermGroupRequestCoTermGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCoTermGroupRequestCoTermGroupBuilder {
    display_name: Option<String>,
    subscriptions: Option<Vec<String>>,
}

impl CreateCoTermGroupRequestCoTermGroupBuilder {
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn subscriptions(mut self, value: Vec<String>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCoTermGroupRequestCoTermGroup`].
    pub fn build(self) -> Result<CreateCoTermGroupRequestCoTermGroup, BuildError> {
        Ok(CreateCoTermGroupRequestCoTermGroup {
            display_name: self.display_name,
            subscriptions: self.subscriptions,
        })
    }
}
