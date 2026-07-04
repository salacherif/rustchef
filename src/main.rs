mod cli;
mod operations;
mod utils;

use anyhow::Result;
use clap::Parser;
use cli::Cli;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let output = operations::run(cli)?;
    println!("{output}");
    Ok(())
}
