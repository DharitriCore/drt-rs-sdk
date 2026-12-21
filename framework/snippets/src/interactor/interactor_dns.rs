use dharitri_sc_scenario::{
    dharitri_sc::{chain_core::std::new_address::compute_new_address, types::Address},
    scenario_format::value_interpreter::keccak256,
};

fn get_initial_dns_address() -> Address {
    Address::from_slice(&[1u8; 32])
}

fn compute_dns_address_for_shard_id(shard_id: u8) -> Address {
    let initial_dns_address = get_initial_dns_address();
    let initial_dns_address_slice = initial_dns_address.as_array();
    let shard_identifier = &[0u8, shard_id];
    let deployer_pubkey_prefix =
        &initial_dns_address_slice[0..initial_dns_address_slice.len() - shard_identifier.len()];

    let deployer_pubkey = [deployer_pubkey_prefix, shard_identifier].concat();
    let deployer_address = Address::from_slice(&deployer_pubkey);
    compute_new_address(&deployer_address, 0)
}

fn shard_id_from_name(name: &str) -> u8 {
    let name_hash = keccak256(name.as_bytes());
    name_hash[31]
}

pub fn dns_address_for_name(name: &str) -> Address {
    let shard_id = shard_id_from_name(name);
    compute_dns_address_for_shard_id(shard_id)
}

#[test]
fn test_compute_dns_address() {
    assert_eq!(
        compute_dns_address_for_shard_id(0).to_bech32_default(),
        "drt1qqqqqqqqqqqqqpgqnhvsujzd95jz6fyv3ldmynlf97tscs9nqqqqgewses"
    );
    assert_eq!(
        compute_dns_address_for_shard_id(1).to_bech32_default(),
        "drt1qqqqqqqqqqqqqpgqysmcsfkqed279x6jvs694th4e4v50p4pqqqsmjndc3"
    );
    assert_eq!(
        compute_dns_address_for_shard_id(2).to_bech32_default(),
        "drt1qqqqqqqqqqqqqpgqnk5fq8sgg4vc63ffzf7qez550xe2l5jgqqpqygxwm7"
    );
}

#[test]
fn test_dns_for_name() {
    assert_eq!(
        dns_address_for_name("test.numbat")
            .to_bech32_default()
            .bech32,
        "drt1qqqqqqqqqqqqqpgqydsrr9rw6wgl83dm7mgyqzr7khqp982zqp4q36cj29"
    );
    assert_eq!(
        dns_address_for_name("helloworld.numbat")
            .to_bech32_default()
            .bech32,
        "drt1qqqqqqqqqqqqqpgq37fmv57uqkayxctplh4swkw9vfz2jawvqqyqsqlm3z"
    );
}
