pub use crate::prelude::*;

/// The type of offer.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType {
    Addon,
    Alternatives,
    CrossSell,
    Crossgrade,
    Downgrade,
    Downsell,
    Upsell,
    Upgrade,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Addon => serializer.serialize_str("addon"),
            Self::Alternatives => serializer.serialize_str("alternatives"),
            Self::CrossSell => serializer.serialize_str("cross-sell"),
            Self::Crossgrade => serializer.serialize_str("crossgrade"),
            Self::Downgrade => serializer.serialize_str("downgrade"),
            Self::Downsell => serializer.serialize_str("downsell"),
            Self::Upsell => serializer.serialize_str("upsell"),
            Self::Upgrade => serializer.serialize_str("upgrade"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "addon" => Ok(Self::Addon),
            "alternatives" => Ok(Self::Alternatives),
            "cross-sell" => Ok(Self::CrossSell),
            "crossgrade" => Ok(Self::Crossgrade),
            "downgrade" => Ok(Self::Downgrade),
            "downsell" => Ok(Self::Downsell),
            "upsell" => Ok(Self::Upsell),
            "upgrade" => Ok(Self::Upgrade),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAllOffersforProductByOfferTypeSuccessResponseProductsItemOffersItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Addon => write!(f, "addon"),
            Self::Alternatives => write!(f, "alternatives"),
            Self::CrossSell => write!(f, "cross-sell"),
            Self::Crossgrade => write!(f, "crossgrade"),
            Self::Downgrade => write!(f, "downgrade"),
            Self::Downsell => write!(f, "downsell"),
            Self::Upsell => write!(f, "upsell"),
            Self::Upgrade => write!(f, "upgrade"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
