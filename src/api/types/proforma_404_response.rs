pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma404Response {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The request outcome.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Proforma404ResponseError>,
}

impl Proforma404Response {
    pub fn builder() -> Proforma404ResponseBuilder {
        <Proforma404ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma404ResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<Proforma404ResponseError>,
}

impl Proforma404ResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: Proforma404ResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Proforma404Response`].
    pub fn build(self) -> Result<Proforma404Response, BuildError> {
        Ok(Proforma404Response {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
