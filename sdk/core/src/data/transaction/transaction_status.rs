use serde::{Deserialize, Serialize};

/// Defines a response from the node holding the transaction status.
///
/// Corresponds to [`ResponseTxStatus`](https://github.com/DharitriCore/drt-go-chain-proxy/blob/master/data/transaction.go) in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseTxStatus {
    pub status: String,
}

/// Response envelope for the `/transaction/{hash}/status` endpoint.
/// The proxy constructs the data field inline; there is no named wrapper type in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatus {
    pub error: String,
    pub code: String,
    pub data: Option<ResponseTxStatus>,
}
