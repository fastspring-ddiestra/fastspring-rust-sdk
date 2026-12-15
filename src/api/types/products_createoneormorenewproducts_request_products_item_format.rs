pub use crate::prelude::*;

/// The format of the product.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateoneormorenewproductsRequestProductsItemFormat {
    Digital,
    Physical,
    DigitalAndPhysical,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateoneormorenewproductsRequestProductsItemFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Digital => serializer.serialize_str("digital"),
            Self::Physical => serializer.serialize_str("physical"),
            Self::DigitalAndPhysical => serializer.serialize_str("digital-and-physical"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateoneormorenewproductsRequestProductsItemFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "digital" => Ok(Self::Digital),
            "physical" => Ok(Self::Physical),
            "digital-and-physical" => Ok(Self::DigitalAndPhysical),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateoneormorenewproductsRequestProductsItemFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Digital => write!(f, "digital"),
            Self::Physical => write!(f, "physical"),
            Self::DigitalAndPhysical => write!(f, "digital-and-physical"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
