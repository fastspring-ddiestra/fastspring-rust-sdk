pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateasingleeventRequest {
    /// Indicates whether the event has been processed.
    #[serde(default)]
    pub processed: bool,
}

impl UpdateasingleeventRequest {
    pub fn builder() -> UpdateasingleeventRequestBuilder {
        <UpdateasingleeventRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateasingleeventRequestBuilder {
    processed: Option<bool>,
}

impl UpdateasingleeventRequestBuilder {
    pub fn processed(mut self, value: bool) -> Self {
        self.processed = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateasingleeventRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`processed`](UpdateasingleeventRequestBuilder::processed)
    pub fn build(self) -> Result<UpdateasingleeventRequest, BuildError> {
        Ok(UpdateasingleeventRequest {
            processed: self
                .processed
                .ok_or_else(|| BuildError::missing_field("processed"))?,
        })
    }
}
