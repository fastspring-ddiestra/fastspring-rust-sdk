pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Proforma500Response {
    /// The action performed by the API call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The request outcome.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Proforma500ResponseError>,
}

impl Proforma500Response {
    pub fn builder() -> Proforma500ResponseBuilder {
        <Proforma500ResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct Proforma500ResponseBuilder {
    action: Option<String>,
    result: Option<String>,
    error: Option<Proforma500ResponseError>,
}

impl Proforma500ResponseBuilder {
    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }

    pub fn error(mut self, value: Proforma500ResponseError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Proforma500Response`].
    pub fn build(self) -> Result<Proforma500Response, BuildError> {
        Ok(Proforma500Response {
            action: self.action,
            result: self.result,
            error: self.error,
        })
    }
}
