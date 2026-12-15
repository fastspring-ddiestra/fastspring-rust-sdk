pub use crate::prelude::*;

/// ID of the cancel reason selected during cancellation.
///
///
/// If `reasonId` is provided, it overrides `reasonName`.
///
///
/// Each ID corresponds to a predefined system reason name:
/// - 1 – cost
/// - 2 – need
/// - 3 – usability
/// - 4 – support
/// - 5 – integration
/// - 6 – alternative
/// - 7 – other
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateResponseRequestCancelSurveyReasonId {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateResponseRequestCancelSurveyReasonId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::One => serializer.serialize_str("1"),
            Self::Two => serializer.serialize_str("2"),
            Self::Three => serializer.serialize_str("3"),
            Self::Four => serializer.serialize_str("4"),
            Self::Five => serializer.serialize_str("5"),
            Self::Six => serializer.serialize_str("6"),
            Self::Seven => serializer.serialize_str("7"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateResponseRequestCancelSurveyReasonId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1" => Ok(Self::One),
            "2" => Ok(Self::Two),
            "3" => Ok(Self::Three),
            "4" => Ok(Self::Four),
            "5" => Ok(Self::Five),
            "6" => Ok(Self::Six),
            "7" => Ok(Self::Seven),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateResponseRequestCancelSurveyReasonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One => write!(f, "1"),
            Self::Two => write!(f, "2"),
            Self::Three => write!(f, "3"),
            Self::Four => write!(f, "4"),
            Self::Five => write!(f, "5"),
            Self::Six => write!(f, "6"),
            Self::Seven => write!(f, "7"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
