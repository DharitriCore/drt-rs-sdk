use serde::{Deserialize, Serialize};

/// Follows the format of the data field of a transaction cost request.
///
/// Corresponds to [`TxCostResponseData`](https://github.com/DharitriCore/drt-go-chain-proxy/blob/master/data/transaction.go) in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TxCostResponseData {
    pub tx_gas_units: u64,
    pub return_message: String,
}

/// Defines a response from the node holding the transaction cost.
///
/// Corresponds to [`ResponseTxCost`](https://github.com/DharitriCore/drt-go-chain-proxy/blob/master/data/transaction.go) in drt-go-chain-proxy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseTxCost {
    pub data: Option<TxCostResponseData>,
    pub error: String,
    pub code: String,
}
