//! Standalone Live composition entry point. Default startup is offline.
#[cfg(feature = "live-depth")]
mod depth_command;
#[cfg(feature = "live-depth-ws")]
pub mod live_depth;
#[cfg(feature = "live-trades")]
mod live_trades;
#[cfg(feature = "live-trades")]
mod trade_command;
#[cfg(feature = "trade-recovery")]
pub mod trade_recovery;

fn main() -> std::process::ExitCode {
    #[cfg(feature = "live-depth")]
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "depth") {
        return match depth_command::execute() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Live depth session failed: {e}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    #[cfg(feature = "live-trades")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "trades")
    {
        return match trade_command::execute() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Live trade session failed: {e}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    println!("MarketForge Live: offline startup complete");
    std::process::ExitCode::SUCCESS
}
