pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateCoTermGroupRequest {
    /// The operation to perform on the group.
    pub action: UpdateCoTermGroupRequestAction,
    /// Optional new name for the group.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// If true, returns an estimate without executing changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<bool>,
    /// If true, executes changes immediately with proration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prorate: Option<bool>,
    /// List of Subscription IDs to add or remove.
    #[serde(default)]
    pub subscriptions: Vec<String>,
}

impl UpdateCoTermGroupRequest {
    pub fn builder() -> UpdateCoTermGroupRequestBuilder {
        <UpdateCoTermGroupRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCoTermGroupRequestBuilder {
    action: Option<UpdateCoTermGroupRequestAction>,
    display_name: Option<String>,
    preview: Option<bool>,
    prorate: Option<bool>,
    subscriptions: Option<Vec<String>>,
}

impl UpdateCoTermGroupRequestBuilder {
    pub fn action(mut self, value: UpdateCoTermGroupRequestAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn preview(mut self, value: bool) -> Self {
        self.preview = Some(value);
        self
    }

    pub fn prorate(mut self, value: bool) -> Self {
        self.prorate = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<String>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCoTermGroupRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](UpdateCoTermGroupRequestBuilder::action)
    /// - [`subscriptions`](UpdateCoTermGroupRequestBuilder::subscriptions)
    pub fn build(self) -> Result<UpdateCoTermGroupRequest, BuildError> {
        Ok(UpdateCoTermGroupRequest {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            display_name: self.display_name,
            preview: self.preview,
            prorate: self.prorate,
            subscriptions: self
                .subscriptions
                .ok_or_else(|| BuildError::missing_field("subscriptions"))?,
        })
    }
}
