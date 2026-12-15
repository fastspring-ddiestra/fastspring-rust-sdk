use crate::{ApiError, ClientConfig, HttpClient};

pub mod v1;
pub use v1::V1Client;
pub struct DataClient {
    pub http_client: HttpClient,
    pub v1: V1Client,
}

impl DataClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            v1: V1Client::new(config.clone())?,
        })
    }
}
