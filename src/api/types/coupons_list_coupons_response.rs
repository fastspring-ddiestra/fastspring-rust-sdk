pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListCouponsResponse {
    /// Array of coupon path identifiers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupons: Option<Vec<String>>,
}

impl ListCouponsResponse {
    pub fn builder() -> ListCouponsResponseBuilder {
        <ListCouponsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListCouponsResponseBuilder {
    coupons: Option<Vec<String>>,
}

impl ListCouponsResponseBuilder {
    pub fn coupons(mut self, value: Vec<String>) -> Self {
        self.coupons = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListCouponsResponse`].
    pub fn build(self) -> Result<ListCouponsResponse, BuildError> {
        Ok(ListCouponsResponse {
            coupons: self.coupons,
        })
    }
}
