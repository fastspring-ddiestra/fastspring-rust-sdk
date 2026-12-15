pub use crate::prelude::*;

/// Field to sort by. Options include:
/// - `creationTime`: Time the survey was submitted
/// - `reasonId`: Cancel reason ID
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryResponseRequestSortingField {
    CreationTime,
    ReasonId,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryResponseRequestSortingField {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CreationTime => serializer.serialize_str("creationTime"),
            Self::ReasonId => serializer.serialize_str("reasonId"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryResponseRequestSortingField {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "creationTime" => Ok(Self::CreationTime),
            "reasonId" => Ok(Self::ReasonId),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryResponseRequestSortingField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreationTime => write!(f, "creationTime"),
            Self::ReasonId => write!(f, "reasonId"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
