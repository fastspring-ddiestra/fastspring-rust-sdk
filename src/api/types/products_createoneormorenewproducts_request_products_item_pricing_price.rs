pub use crate::prelude::*;

/// The price for the product in different currencies.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingPrice {
    /// Price in USD.
    #[serde(rename = "USD")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Price in EUR.
    #[serde(rename = "EUR")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub eur: Option<f64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingPrice {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemPricingPriceBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingPriceBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn eur(mut self, value: f64) -> Self {
        self.eur = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`usd`](CreateoneormorenewproductsRequestProductsItemPricingPriceBuilder::usd)
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingPrice, BuildError> {
        Ok(CreateoneormorenewproductsRequestProductsItemPricingPrice {
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
            eur: self.eur,
        })
    }
}
