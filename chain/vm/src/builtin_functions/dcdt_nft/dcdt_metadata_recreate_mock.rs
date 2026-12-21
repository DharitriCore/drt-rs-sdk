use dharitri_chain_core::types::ReturnCode;

use crate::{
    blockchain::state::DcdtInstanceMetadata,
    chain_core::builtin_func_names::DCDT_METADATA_RECREATE_FUNC_NAME,
    host::context::{BlockchainUpdate, TxCache, TxInput, TxLog, TxResult},
    host::runtime::{RuntimeInstanceCallLambda, RuntimeRef},
    types::{top_decode_u64, top_encode_u64},
};

use super::super::builtin_func_trait::BuiltinFunction;

pub struct DCDTMetadataRecreate;

impl BuiltinFunction for DCDTMetadataRecreate {
    fn name(&self) -> &str {
        DCDT_METADATA_RECREATE_FUNC_NAME
    }

    fn execute<F>(
        &self,
        tx_input: TxInput,
        tx_cache: TxCache,
        _runtime: &RuntimeRef,
        _f: F,
    ) -> (TxResult, BlockchainUpdate)
    where
        F: RuntimeInstanceCallLambda,
    {
        if tx_input.args.len() < 6 {
            let err_result = TxResult::from_vm_error("DCDTMetaDataRecreate too few arguments");
            return (err_result, BlockchainUpdate::empty());
        }
        assert!(
            tx_input.to == tx_input.from,
            "DCDTMetaDataRecreate expects that to == from"
        );

        let token_identifier = tx_input.args[0].as_slice();
        let nonce = top_decode_u64(tx_input.args[1].as_slice());
        let name = tx_input.args[2].clone();
        let royalties = top_decode_u64(tx_input.args[3].as_slice());
        let hash = tx_input.args[4].clone();
        let attributes = tx_input.args[5].clone();
        let uris = tx_input.args[6..].to_vec();

        tx_cache.with_account_mut(&tx_input.from, |account| {
            let dcdt_data = account
                .dcdt
                .get_mut_by_identifier(token_identifier)
                .unwrap_or_else(|| panic!("DCDTMetaDataRecreate: token not found"));

            let instance = dcdt_data
                .instances
                .get_mut_by_nonce(nonce)
                .unwrap_or_else(|| panic!("DCDTMetaDataRecreate: nonce not found"));

            // Recreate replaces all metadata fields unconditionally.
            instance.metadata = DcdtInstanceMetadata {
                name,
                creator: instance.metadata.creator.clone(),
                royalties,
                hash: Some(hash),
                uri: uris,
                attributes,
            };
        });

        let dcdt_metadata_recreate_log = TxLog {
            address: tx_input.from,
            endpoint: DCDT_METADATA_RECREATE_FUNC_NAME.into(),
            topics: vec![
                token_identifier.to_vec(),
                top_encode_u64(nonce),
                Vec::new(), // value = 0
            ],
            data: vec![],
        };

        let tx_result = TxResult {
            result_status: ReturnCode::Success,
            result_logs: vec![dcdt_metadata_recreate_log],
            ..Default::default()
        };

        (tx_result, tx_cache.into_blockchain_updates())
    }
}
