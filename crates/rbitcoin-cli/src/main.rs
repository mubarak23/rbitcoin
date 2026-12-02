#![forbid(unsafe_code)]

use rbitcoin_cli::cli_main;
use std::process::ExitCode;

#[global_allocator]
static GLOBAL: mimalloc_safe::MiMalloc = mimalloc_safe::MiMalloc;

#[doc(hidden)]
pub fn main() -> ExitCode {
    cli_main(std::env::args_os())
}
