pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DiscountResponseConfig {
    #[serde(flatten)]
    pub discount_config_fields: DiscountConfig,
    #[serde(flatten)]
    pub multi_discount_info_fields: MultiDiscountInfo,
}

impl DiscountResponseConfig {
    pub fn builder() -> DiscountResponseConfigBuilder {
        <DiscountResponseConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DiscountResponseConfigBuilder {
    discount_config_fields: Option<DiscountConfig>,
    multi_discount_info_fields: Option<MultiDiscountInfo>,
}

impl DiscountResponseConfigBuilder {
    pub fn discount_config_fields(mut self, value: DiscountConfig) -> Self {
        self.discount_config_fields = Some(value);
        self
    }

    pub fn multi_discount_info_fields(mut self, value: MultiDiscountInfo) -> Self {
        self.multi_discount_info_fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DiscountResponseConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`discount_config_fields`](DiscountResponseConfigBuilder::discount_config_fields)
    /// - [`multi_discount_info_fields`](DiscountResponseConfigBuilder::multi_discount_info_fields)
    pub fn build(self) -> Result<DiscountResponseConfig, BuildError> {
        Ok(DiscountResponseConfig {
            discount_config_fields: self
                .discount_config_fields
                .ok_or_else(|| BuildError::missing_field("discount_config_fields"))?,
            multi_discount_info_fields: self
                .multi_discount_info_fields
                .ok_or_else(|| BuildError::missing_field("multi_discount_info_fields"))?,
        })
    }
}
