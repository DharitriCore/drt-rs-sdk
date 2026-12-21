use clap::{Args, Parser, Subcommand};

/// ForwarderBlind Interact CLI
#[derive(Default, PartialEq, Eq, Debug, Parser)]
#[command(version, about)]
#[command(propagate_version = true)]
pub struct InteractCli {
    #[command(subcommand)]
    pub command: Option<InteractCliCommand>,
}

/// ForwarderBlind Interact CLI Commands
#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum InteractCliCommand {
    #[command(name = "deploy", about = "Deploy contract")]
    Deploy,
    #[command(name = "wrap", about = "Wrap REWA into WREWA")]
    WrapRewa(WrapRewaArgs),
    #[command(name = "swap1", about = "Swap WREWA for USDC")]
    Swap1(Swap1Args),
    #[command(name = "swap2", about = "Swap USDC for WREWA")]
    Swap2(Swap2Args),
    #[command(
        name = "get-rate",
        about = "Get the approximate WREWA -> USDC conversion rate"
    )]
    GetRate(GetRateArgs),
    #[command(
        name = "get-liquidity",
        about = "Show the liquidity reserves in the WREWA/USDC pair"
    )]
    GetLiquidity,
    #[command(
        name = "drain",
        about = "Drain WREWA and USDC balances from the forwarder contract back to the owner"
    )]
    Drain,
    #[command(
        name = "balances",
        about = "Display REWA (wallets only), WREWA, and USDC balances for all wallets and contracts"
    )]
    Balances,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct Swap1Args {
    #[command(subcommand)]
    pub method: SwapWrewaForUsdcMethod,
}

#[derive(Clone, PartialEq, Eq, Debug, Args)]
pub struct Swap2Args {
    #[command(subcommand)]
    pub method: SwapUsdcForWrewaMethod,
}

#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum SwapWrewaForUsdcMethod {
    #[command(name = "direct", about = "Swap directly on the DEX pair")]
    Direct(SwapWrewaForUsdcArgs),
    #[command(name = "sync", about = "Swap via forwarder-blind using blind_sync")]
    Sync(SwapWrewaForUsdcArgs),
    #[command(
        name = "async1",
        about = "Swap via forwarder-blind using blind_async_v1"
    )]
    Async1(SwapWrewaForUsdcArgs),
    #[command(
        name = "async2",
        about = "Swap via forwarder-blind using blind_async_v2"
    )]
    Async2(SwapWrewaForUsdcArgs),
    #[command(
        name = "te",
        about = "Swap via forwarder-blind using blind_transf_exec"
    )]
    Te(SwapWrewaForUsdcArgs),
}

#[derive(Clone, PartialEq, Eq, Debug, Subcommand)]
pub enum SwapUsdcForWrewaMethod {
    #[command(name = "direct", about = "Swap directly on the DEX pair")]
    Direct(SwapUsdcForWrewaArgs),
    #[command(name = "sync", about = "Swap via forwarder-blind using blind_sync")]
    Sync(SwapUsdcForWrewaArgs),
    #[command(
        name = "async1",
        about = "Swap via forwarder-blind using blind_async_v1"
    )]
    Async1(SwapUsdcForWrewaArgs),
    #[command(
        name = "async2",
        about = "Swap via forwarder-blind using blind_async_v2"
    )]
    Async2(SwapUsdcForWrewaArgs),
    #[command(
        name = "te",
        about = "Swap via forwarder-blind using blind_transf_exec"
    )]
    Te(SwapUsdcForWrewaArgs),
}

#[derive(Default, Clone, PartialEq, Eq, Debug, Args)]
pub struct WrapRewaArgs {
    /// Amount of REWA to wrap, in denomination (1 REWA = 10^18)
    #[arg(short = 'a', long = "amount")]
    pub amount: u64,
}

#[derive(Default, Clone, PartialEq, Eq, Debug, Args)]
pub struct SwapWrewaForUsdcArgs {
    /// Amount of WREWA to sell
    #[arg(short = 'a', long = "wrewa-amount")]
    pub wrewa_amount: u64,
    /// Minimum amount of USDC to accept (slippage guard)
    #[arg(short = 'm', long = "usdc-amount-min", default_value = "1")]
    pub usdc_amount_min: u64,
}

#[derive(Default, Clone, PartialEq, Eq, Debug, Args)]
pub struct SwapUsdcForWrewaArgs {
    /// Amount of USDC to sell
    #[arg(short = 'a', long = "usdc-amount")]
    pub usdc_amount: u64,
    /// Minimum amount of WREWA to accept (slippage guard)
    #[arg(short = 'm', long = "wrewa-amount-min", default_value = "1")]
    pub wrewa_amount_min: u64,
}

#[derive(Default, Clone, PartialEq, Eq, Debug, Args)]
pub struct GetRateArgs {
    /// Amount of WREWA to price (default: 1 REWA = 10^18)
    #[arg(
        short = 'a',
        long = "wrewa-amount",
        default_value = "1000000000000000000"
    )]
    pub wrewa_amount: u64,
}
