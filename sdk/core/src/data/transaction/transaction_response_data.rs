use serde::{Deserialize, Serialize};

/// Represents the format of the data field of a transaction response.
///
/// Corresponds to [`TransactionResponseData`](https://github.com/DharitriCore/drt-go-chain-proxy/blob/master/data/transaction.go) in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionResponseData {
    pub tx_hash: String,
}

/// Response envelope holding the resulting transaction hash.
///
/// Corresponds to [`ResponseTransaction`](https://github.com/DharitriCore/drt-go-chain-proxy/blob/master/data/transaction.go) in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseTransaction {
    pub error: String,
    pub code: String,
    pub data: Option<TransactionResponseData>,
}
