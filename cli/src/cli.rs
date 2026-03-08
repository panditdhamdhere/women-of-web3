use clap::{Parser, Subcommand};
use eyre::{eyre, Result};

#[derive(Parser)]
#[command(
    name = "women-of-web3",
    about = "🌸 Permanent on-chain tribute wall for Women of Web3 — IWD 2026",
    version,
    propagate_version = true,
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a new tribute for a woman in Web3
    #[command(visible_aliases = ["submit", "a"])]
    Add {
        /// Name of the woman being honored
        #[arg(short = 'n', long, required = true)]
        honoree: String,

        /// Your tribute message (max 500 chars)
        #[arg(short = 'm', long, required = true)]
        message: String,
    },

    /// List tributes from the chain
    #[command(visible_aliases = ["list", "l"])]
    Ls {
        /// Max number of tributes to display (default: 10)
        #[arg(short, long, default_value = "10")]
        limit: u64,

        /// Show oldest tributes first
        #[arg(short, long, default_value = "false")]
        reverse: bool,
    },

    /// Show total number of tributes on-chain
    #[command(visible_alias = "c")]
    Count,

    /// Find tributes by wallet address
    #[command(visible_aliases = ["search", "f"])]
    Find {
        /// Wallet address to filter by
        #[arg(short, long, required = true)]
        address: String,
    },

    /// Show current config and connection info
    #[command(visible_alias = "i")]
    Info,
}

impl Commands {
    pub fn validate(&self) -> Result<()> {
        match self {
            Commands::Add { honoree, message } => {
                if honoree.trim().is_empty() {
                    return Err(eyre!("honoree must not be empty"));
                }
                if message.len() > 500 {
                    return Err(eyre!(
                        "message must not exceed 500 characters (got {})",
                        message.len()
                    ));
                }
                Ok(())
            }
            Commands::Find { address } => {
                if !address.starts_with("0x") {
                    return Err(eyre!("address must start with '0x'"));
                }
                if address.len() != 42 {
                    return Err(eyre!(
                        "address must be exactly 42 characters (got {})",
                        address.len()
                    ));
                }
                Ok(())
            }
            Commands::Ls { .. } | Commands::Count | Commands::Info => Ok(()),
        }
    }
}
