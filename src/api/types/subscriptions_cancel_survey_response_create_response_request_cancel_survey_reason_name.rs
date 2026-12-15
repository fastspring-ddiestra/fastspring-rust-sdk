pub use crate::prelude::*;

/// Optional. Used only if `reasonId` is not provided. Must exactly match a valid reason name.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateResponseRequestCancelSurveyReasonName {
    Cost,
    Need,
    Usability,
    Support,
    Integration,
    Alternative,
    Other,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateResponseRequestCancelSurveyReasonName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Cost => serializer.serialize_str("cost"),
            Self::Need => serializer.serialize_str("need"),
            Self::Usability => serializer.serialize_str("usability"),
            Self::Support => serializer.serialize_str("support"),
            Self::Integration => serializer.serialize_str("integration"),
            Self::Alternative => serializer.serialize_str("alternative"),
            Self::Other => serializer.serialize_str("other"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateResponseRequestCancelSurveyReasonName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "cost" => Ok(Self::Cost),
            "need" => Ok(Self::Need),
            "usability" => Ok(Self::Usability),
            "support" => Ok(Self::Support),
            "integration" => Ok(Self::Integration),
            "alternative" => Ok(Self::Alternative),
            "other" => Ok(Self::Other),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateResponseRequestCancelSurveyReasonName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cost => write!(f, "cost"),
            Self::Need => write!(f, "need"),
            Self::Usability => write!(f, "usability"),
            Self::Support => write!(f, "support"),
            Self::Integration => write!(f, "integration"),
            Self::Alternative => write!(f, "alternative"),
            Self::Other => write!(f, "other"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
