pub use crate::prelude::*;

/// Defines the behavior for the quantity of the product, such as whether it's allowed to be purchased in different quantities.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior {
    Allow,
    Lock,
    Hide,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Allow => serializer.serialize_str("allow"),
            Self::Lock => serializer.serialize_str("lock"),
            Self::Hide => serializer.serialize_str("hide"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "allow" => Ok(Self::Allow),
            "lock" => Ok(Self::Lock),
            "hide" => Ok(Self::Hide),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateoneormorenewproductsRequestProductsItemPricingQuantityBehavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Allow => write!(f, "allow"),
            Self::Lock => write!(f, "lock"),
            Self::Hide => write!(f, "hide"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
