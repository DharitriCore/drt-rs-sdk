#!/bin/bash

NETWORK=devnet      # choose: devnet, testnet, mainnet, chain-simulator
TOOL_VARIANT=source # choose: sc-meta, source, drtpy

# ── Tool selection ─────────────────────────────────────────────────────────────
case "${TOOL_VARIANT}" in
    sc-meta) BASE=(sc-meta)                                      ;;
    source)  BASE=(cargo run --manifest-path ../Cargo.toml --)   ;;
    drtpy)    BASE=(drtpy --verbose)                               ;;
esac

TX_TOOL=("${BASE[@]}" tx)
# ──────────────────────────────────────────────────────────────────────────────

ALICE="../../../sdk/core/src/test_wallets/alice.pem"

case "${NETWORK}" in
    devnet)           PROXY=https://devnet-gateway.dharitri.org;  CHAIN=D      ;;
    testnet)          PROXY=https://testnet-gateway.dharitri.org; CHAIN=T      ;;
    mainnet)          PROXY=https://gateway.dharitri.org;         CHAIN=1      ;;
    chain-simulator)  PROXY=http://localhost:8085;                  CHAIN=chain  ;;
esac

OUTFILE_TRANSFER="transfer-${NETWORK}.interaction.json"

transfer1() {
    RECEIVER=drt1spyavw0956vq68xj8y4tenjpq2wd5a9p2c6j8gsz7ztyrnpxrruqlqde3c
    REWA_VALUE=10000000000000000 # 0.01 REWA

    "${TX_TOOL[@]}" new \
        --pem="${ALICE}" \
        --receiver="${RECEIVER}" \
        --value="${REWA_VALUE}" \
        --gas-limit=50000 \
        --proxy="${PROXY}" \
        --chain="${CHAIN}" \
        --outfile="${OUTFILE_TRANSFER}" \
        --send \
        --wait-result \
        || return
}

transfer2() {
    RECEIVER=drt1spyavw0956vq68xj8y4tenjpq2wd5a9p2c6j8gsz7ztyrnpxrruqlqde3c
    USDC_AMOUNT=10000 # 0.01 USDC (6 decimals)
    REWA_VALUE=10000000000000000 # 0.01 REWA

    "${TX_TOOL[@]}" new \
        --pem="${ALICE}" \
        --receiver="${RECEIVER}" \
        --token-transfers \
            "USDC-350c4e" "${USDC_AMOUNT}" \
            "REWA-000000" "${REWA_VALUE}" \
        --gas-limit=800000 \
        --proxy="${PROXY}" \
        --chain="${CHAIN}" \
        --outfile="${OUTFILE_TRANSFER}" \
        --send \
        --wait-result \
        || return
}

# transfer3 uses --payments (TOKEN-ID NONCE AMOUNT triples), which is sc-meta only and NOT supported by drtpy.
transfer3() {
    RECEIVER=drt1spyavw0956vq68xj8y4tenjpq2wd5a9p2c6j8gsz7ztyrnpxrruqlqde3c
    USDC_AMOUNT=10000 # 0.01 USDC (6 decimals), nonce 0 (fungible)
    REWA_VALUE=10000000000000000 # 0.01 REWA

    "${TX_TOOL[@]}" new \
        --pem="${ALICE}" \
        --receiver="${RECEIVER}" \
        --payments \
            "USDC-350c4e" 0 "${USDC_AMOUNT}" \
            "REWA-000000" "${REWA_VALUE}" \
        --gas-limit=800000 \
        --proxy="${PROXY}" \
        --chain="${CHAIN}" \
        --outfile="${OUTFILE_TRANSFER}" \
        --send \
        --wait-result \
        || return
}
