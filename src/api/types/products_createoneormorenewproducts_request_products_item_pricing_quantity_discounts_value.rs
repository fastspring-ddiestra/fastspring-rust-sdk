pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue {
    Double(f64),

    StringToDoubleMap(HashMap<String, f64>),
}

impl CreateoneormorenewproductsRequestProductsItemPricingQuantityDiscountsValue {
    pub fn is_double(&self) -> bool {
        matches!(self, Self::Double(_))
    }

    pub fn is_string_to_double_map(&self) -> bool {
        matches!(self, Self::StringToDoubleMap(_))
    }

    pub fn as_double(&self) -> Option<&f64> {
        match self {
            Self::Double(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_double(self) -> Option<f64> {
        match self {
            Self::Double(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_string_to_double_map(&self) -> Option<&HashMap<String, f64>> {
        match self {
            Self::StringToDoubleMap(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string_to_double_map(self) -> Option<HashMap<String, f64>> {
        match self {
            Self::StringToDoubleMap(value) => Some(value),
            _ => None,
        }
    }
}
