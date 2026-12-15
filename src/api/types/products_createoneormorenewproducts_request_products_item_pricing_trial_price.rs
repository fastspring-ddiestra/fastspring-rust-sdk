pub use crate::prelude::*;

/// The price for the trial period in different currencies. This is mandatory if `paidTrial` is true.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateoneormorenewproductsRequestProductsItemPricingTrialPrice {
    /// Trial price in USD.
    #[serde(rename = "USD")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usd: Option<f64>,
    /// Trial price in EUR.
    #[serde(rename = "EUR")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub eur: Option<f64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingTrialPrice {
    pub fn builder() -> CreateoneormorenewproductsRequestProductsItemPricingTrialPriceBuilder {
        <CreateoneormorenewproductsRequestProductsItemPricingTrialPriceBuilder as Default>::default(
        )
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateoneormorenewproductsRequestProductsItemPricingTrialPriceBuilder {
    usd: Option<f64>,
    eur: Option<f64>,
}

impl CreateoneormorenewproductsRequestProductsItemPricingTrialPriceBuilder {
    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn eur(mut self, value: f64) -> Self {
        self.eur = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateoneormorenewproductsRequestProductsItemPricingTrialPrice`].
    pub fn build(
        self,
    ) -> Result<CreateoneormorenewproductsRequestProductsItemPricingTrialPrice, BuildError> {
        Ok(
            CreateoneormorenewproductsRequestProductsItemPricingTrialPrice {
                usd: self.usd,
                eur: self.eur,
            },
        )
    }
}
