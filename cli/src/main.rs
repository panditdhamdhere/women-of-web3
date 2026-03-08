mod cli;
mod config;
mod contract;
mod display;

use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use config::AppConfig;
use contract::TributeClient;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    display::print_banner();

    let cli = Cli::parse();

    if let Err(e) = cli.command.validate() {
        display::print_error(&e.to_string());
        std::process::exit(1);
    }

    let config = match AppConfig::load() {
        Ok(c) => c,
        Err(e) => {
            display::print_error(&e.to_string());
            std::process::exit(1);
        }
    };

    let client = match TributeClient::new(&config).await {
        Ok(c) => c,
        Err(e) => {
            display::print_error(&e.to_string());
            std::process::exit(1);
        }
    };

    match &cli.command {
        Commands::Add { honoree, message } => {
            println!(
                "  Submitting tribute for {}...",
                honoree.as_str().bright_magenta().bold()
            );
            println!("  Connecting to {}...\n", config.chain_name().cyan());
            match client.submit(honoree, message).await {
                Ok(tx_hash) => display::print_success(&tx_hash, &config),
                Err(e) => {
                    display::print_error(&e.to_string());
                    std::process::exit(1);
                }
            }
        }
        Commands::Ls { limit, reverse } => {
            println!("  Fetching up to {} tributes from chain...\n", limit);
            match client.get_all(*limit, *reverse).await {
                Ok(tributes) if tributes.is_empty() => display::print_empty(),
                Ok(tributes) => {
                    for tribute in &tributes {
                        display::print_tribute(tribute);
                    }
                    println!(
                        "  Showing {} of {} total tributes.",
                        tributes.len(),
                        client.count().await.unwrap_or(0)
                    );
                }
                Err(e) => {
                    display::print_error(&e.to_string());
                    std::process::exit(1);
                }
            }
        }
        Commands::Count => match client.count().await {
            Ok(n) => display::print_count(n, config.chain_name()),
            Err(e) => {
                display::print_error(&e.to_string());
                std::process::exit(1);
            }
        },
        Commands::Find { address } => {
            println!(
                "  Searching tributes from {}...\n",
                display::shorten_address(address).cyan()
            );
            match client.get_by_address(address).await {
                Ok(tributes) if tributes.is_empty() => display::print_empty(),
                Ok(tributes) => tributes.iter().for_each(|t| display::print_tribute(t)),
                Err(e) => {
                    display::print_error(&e.to_string());
                    std::process::exit(1);
                }
            }
        }
        Commands::Info => {
            display::print_info(&config);
        }
    }
}
