pub use crate::prelude::*;

/// A specific type of offer available for the product.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetProductsByPthProductsItemOffersItemType {
    Upsell,
    Downsell,
    CrossSell,
    Upgrade,
    Crossgrade,
    Downgrade,
    Addon,
    Alternatives,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetProductsByPthProductsItemOffersItemType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Upsell => serializer.serialize_str("upsell"),
            Self::Downsell => serializer.serialize_str("downsell"),
            Self::CrossSell => serializer.serialize_str("cross-sell"),
            Self::Upgrade => serializer.serialize_str("upgrade"),
            Self::Crossgrade => serializer.serialize_str("crossgrade"),
            Self::Downgrade => serializer.serialize_str("downgrade"),
            Self::Addon => serializer.serialize_str("addon"),
            Self::Alternatives => serializer.serialize_str("alternatives"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetProductsByPthProductsItemOffersItemType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "upsell" => Ok(Self::Upsell),
            "downsell" => Ok(Self::Downsell),
            "cross-sell" => Ok(Self::CrossSell),
            "upgrade" => Ok(Self::Upgrade),
            "crossgrade" => Ok(Self::Crossgrade),
            "downgrade" => Ok(Self::Downgrade),
            "addon" => Ok(Self::Addon),
            "alternatives" => Ok(Self::Alternatives),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetProductsByPthProductsItemOffersItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Upsell => write!(f, "upsell"),
            Self::Downsell => write!(f, "downsell"),
            Self::CrossSell => write!(f, "cross-sell"),
            Self::Upgrade => write!(f, "upgrade"),
            Self::Crossgrade => write!(f, "crossgrade"),
            Self::Downgrade => write!(f, "downgrade"),
            Self::Addon => write!(f, "addon"),
            Self::Alternatives => write!(f, "alternatives"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
