use core::num::NonZeroU64;
use dharitri_sc::{
    chain_core::REWA_000000_TOKEN_IDENTIFIER,
    types::{BigUint, NonZeroBigUint, NonZeroError, Payment, RewaOrDcdtTokenIdentifier},
};
use dharitri_sc_scenario::api::StaticApi;
use std::convert::Infallible;

type SA = StaticApi;

const TOKEN_ID: &str = "MYTOKEN-123456";

#[test]
fn test_payment_try_new_error() {
    // u32
    assert_eq!(Payment::<SA>::try_new(TOKEN_ID, 0, 0u32), Err(NonZeroError));

    // u64 amount
    assert_eq!(Payment::<SA>::try_new(TOKEN_ID, 0, 0u64), Err(NonZeroError));

    // BigUint amount
    assert_eq!(
        Payment::<SA>::try_new(TOKEN_ID, 0, BigUint::<SA>::zero()),
        Err(NonZeroError)
    );
}

#[test]
fn test_payment_try_new_various_types() {
    // u32 amount
    let payment_u32 = Payment::<SA>::try_new(TOKEN_ID, 0, 42u32).unwrap();
    assert_eq!(payment_u32.amount, 42u32);

    // u64 amount
    let payment_u64 = Payment::<SA>::try_new(TOKEN_ID, 0, 123u64).unwrap();
    assert_eq!(payment_u64.amount, 123u64);

    // NonZeroU64 amount
    let nz_u64 = NonZeroU64::new(77u64).unwrap();
    let result: Result<Payment<SA>, Infallible> = Payment::<SA>::try_new(TOKEN_ID, 0, nz_u64);
    let Ok(payment_nz_u64) = result; // infallible
    assert_eq!(payment_nz_u64.amount, 77u64);

    // BigUint amount
    let biguint = BigUint::<SA>::from(999u64);
    let payment_bu = Payment::<SA>::try_new(TOKEN_ID, 0, biguint.clone()).unwrap();
    assert_eq!(payment_bu.amount, biguint);

    // NonZeroBigUint amount
    let nz_biguint = NonZeroBigUint::<SA>::try_from(555u64).unwrap();
    let result: Result<Payment<SA>, Infallible> =
        Payment::<SA>::try_new(TOKEN_ID, 0, nz_biguint.clone());
    let Ok(payment_nzbu) = result; // infallible
    assert_eq!(payment_nzbu.amount, nz_biguint);
}

#[test]
fn test_payment_to_rewa_or_dcdt_token_payment_conversions() {
    type SA = StaticApi;
    const TOKEN_ID_STR: &str = "MYTOKEN-123456";
    let token_id = RewaOrDcdtTokenIdentifier::<SA>::from(TOKEN_ID_STR);
    let nonce = 7u64;
    let amount = 12345u64;

    // Start from Payment object (DCDT)
    let payment_dcdt = Payment::<SA>::try_new(TOKEN_ID_STR, nonce, amount).unwrap();

    // into_rewa_or_dcdt_payment (via Payment)
    let rewa_or_dcdt = payment_dcdt.clone().into_rewa_or_dcdt_payment();
    assert!(rewa_or_dcdt.token_identifier.is_dcdt());
    assert_eq!(rewa_or_dcdt.token_identifier, token_id.clone());
    assert_eq!(rewa_or_dcdt.token_nonce, nonce);
    assert_eq!(rewa_or_dcdt.amount, amount);

    // Example with REWA
    let rewa_amount = 54321u64;
    let payment_rewa =
        Payment::<SA>::try_new(REWA_000000_TOKEN_IDENTIFIER, 0, rewa_amount).unwrap();

    // into_rewa_or_dcdt_payment (via Payment)
    let rewa = payment_rewa.clone().into_rewa_or_dcdt_payment();
    assert!(rewa.token_identifier.is_rewa());
    assert_eq!(
        rewa.token_identifier,
        RewaOrDcdtTokenIdentifier::<SA>::rewa()
    );
    assert_eq!(rewa.token_nonce, 0);
    assert_eq!(rewa.amount, rewa_amount);
}
