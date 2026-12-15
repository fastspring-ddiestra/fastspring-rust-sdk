pub use crate::prelude::*;

/// Metadata for cancel reasons displayed in the survey.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelReason {
    /// Unique ID for the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<CancelReasonId>,
    /// Predefined name for the cancel reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CancelReasonName>,
    /// Label shown to users in the cancel survey UI.
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Whether the reason is currently shown in the survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Long-form explanation of the reason shown in the UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl CancelReason {
    pub fn builder() -> CancelReasonBuilder {
        <CancelReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelReasonBuilder {
    id: Option<CancelReasonId>,
    name: Option<CancelReasonName>,
    display_name: Option<String>,
    enabled: Option<bool>,
    description: Option<String>,
}

impl CancelReasonBuilder {
    pub fn id(mut self, value: CancelReasonId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: CancelReasonName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CancelReason`].
    pub fn build(self) -> Result<CancelReason, BuildError> {
        Ok(CancelReason {
            id: self.id,
            name: self.name,
            display_name: self.display_name,
            enabled: self.enabled,
            description: self.description,
        })
    }
}
