use chrono::{DateTime, Utc};
use colored::Colorize;
use crossterm::{cursor, ExecutableCommand};
use std::io::{stdout, IsTerminal, Write};
use std::time::Duration;

use crate::config::AppConfig;
use crate::contract::TributeData;

const FRAME_MS: u64 = 100;

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Inspiring & technical quotes — rotates each run
const IWD_QUOTES: &[&str] = &[
    "The most dangerous phrase is 'we've always done it this way.' — Grace Hopper",
    "The Analytical Engine weaves algebraic patterns just as the loom weaves flowers. — Ada Lovelace",
    "There was no choice but to be pioneers. — Margaret Hamilton",
    "Teach girls bravery, not perfection. — Reshma Saujani",
    "Don't call yourself a programmer. Call yourself an engineer. — Radia Perlman",
    "When you have a problem, you make something to fix it. — Limor Fried",
    "Innovation thrives when we include everyone. — Fei-Fei Li",
    "All creative people want to do the unexpected. — Hedy Lamarr",
    "Here's to strong women. May we know them. May we be them. May we raise them.",
    "The future is female — and it's on-chain. ✨",
];

fn animations_enabled() -> bool {
    if !std::io::stdout().is_terminal() {
        return false;
    }
    for key in ["NO_ANIMATION", "WOMEN_OF_WEB3_NO_ANIMATION"] {
        if let Ok(v) = std::env::var(key) {
            if v == "1" || v.eq_ignore_ascii_case("true") {
                return false;
            }
        }
    }
    true
}

/// Animated IWD 2026 banner — bloom-in + typing
pub fn print_banner() {
    if animations_enabled() {
        if run_animated_banner().is_err() {
            print_banner_static();
        }
    } else {
        print_banner_static();
    }
}

fn run_animated_banner() -> std::io::Result<()> {
    let mut out = stdout();
    let _ = out.execute(cursor::Hide);

    let lines = [
        "  🌸╔══════════════════════════════════════════════╗🌸",
        "  💜║   Women of Web3 — Tribute Wall            💜║",
        "  🌺║   Honoring Women in Crypto · #IWD2026     🌺║",
        "  🌸╚══════════════════════════════════════════════╝🌸",
    ];
    for (i, line) in lines.iter().enumerate() {
        println!("{}", line.bright_magenta());
        sleep_ms(if i == 1 { FRAME_MS + 60 } else { FRAME_MS });
    }

    println!();
    let burst = "  ✨  Happy International Women's Day 2026!  ✨";
    for c in burst.chars() {
        print!("{}", c.to_string().bright_yellow());
        let _ = out.flush();
        sleep_ms(25);
    }
    println!();
    sleep_ms(200);

    let idx = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as usize)
        .unwrap_or(0)
        % IWD_QUOTES.len();
    let quote = IWD_QUOTES[idx];
    println!();
    print!("    ");
    let _ = out.flush();
    for c in quote.chars() {
        print!("{}", c.to_string().bright_white());
        let _ = out.flush();
        sleep_ms(if c == ' ' { 15 } else { 35 });
    }
    println!();
    println!();

    let _ = out.execute(cursor::Show);
    out.flush()?;
    Ok(())
}

fn print_banner_static() {
    let top = "  🌸╔══════════════════════════════════════════════╗🌸".bright_magenta();
    let mid1 = "  💜║   Women of Web3 — Tribute Wall            💜║".bright_magenta();
    let mid2 = "  🌺║   Honoring Women in Crypto · #IWD2026     🌺║".bright_magenta();
    let bot = "  🌸╚══════════════════════════════════════════════╝🌸".bright_magenta();
    let iwd = "  ✨  Happy International Women's Day 2026!  ✨".bright_yellow();
    let quote = IWD_QUOTES[0];
    println!("{}\n{}\n{}\n{}\n\n{}\n\n    {}\n", top, mid1, mid2, bot, iwd, quote.bright_white());
}

pub fn print_tribute(tribute: &TributeData) {
    let header = format!("✦ Tribute #{}", tribute.id)
        .yellow()
        .bold()
        .to_string();
    let sep = "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
        .dimmed()
        .to_string();
    let honoree = format!("🌸 {}", tribute.honoree)
        .bright_magenta()
        .bold()
        .to_string();
    let message = format!("\"{}\"", tribute.message)
        .white()
        .italic()
        .to_string();
    let by_label = "Submitted by  ".dimmed().to_string();
    let addr = shorten_address(&tribute.submitter).cyan().to_string();
    let timestamp = format_timestamp(tribute.timestamp).dimmed().to_string();

    println!("{}", header);
    println!("{}", sep);
    println!("{}", honoree);
    println!("{}", message);
    println!();
    println!("{}{}", by_label, addr);
    println!("{}", timestamp);
    println!();
}

pub fn print_success(tx_hash: &str, config: &AppConfig) {
    if animations_enabled() {
        run_success_celebration();
    }
    let msg = "✓ Tribute submitted successfully!"
        .bright_green()
        .to_string();
    let tx_line = format!("⛓  TX Hash: {}", tx_hash)
        .bright_green()
        .to_string();
    let base = config.explorer_base_url();
    let url = format!("{}/tx/{}", base, tx_hash);
    let scan = format!("🔍 View on BaseScan: {}", url)
        .bright_green()
        .to_string();
    println!("{}\n{}\n{}", msg, tx_line, scan);
}

fn run_success_celebration() {
    let mut out = stdout();
    let _ = out.execute(cursor::Hide);

    let flowers = ["🌸", "✨", "💜", "🌺", "💫", "💐", "🦋"];
    let flow_len = 7;

    for start in 0..12 {
        let mut line = String::new();
        for i in 0..25 {
            let pos = start + i;
            if pos >= 0 && (pos as usize) < flow_len * 3 {
                let fi = (pos as usize / 2) % flowers.len();
                line.push_str(flowers[fi]);
                line.push(' ');
            } else {
                line.push_str("  ");
            }
        }
        print!("\r  {}", line.trim_end());
        let _ = out.flush();
        sleep_ms(85);
    }

    let celebration_quotes = [
        "Forever on-chain. Forever immutable. ✨",
        "Code is poetry. So are tributes. 🌸",
        "Build in public. Honor in public. 💜",
        "She would be proud — and verified. ⛓",
    ];
    let idx = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as usize)
        .unwrap_or(0)
        % celebration_quotes.len();
    println!();
    println!("    {}", celebration_quotes[idx].bright_yellow());
    sleep_ms(450);

    let _ = out.execute(cursor::Show);
    let _ = out.flush();
}

pub fn print_error(msg: &str) {
    let (hint, full_msg) = enhance_error_msg(msg);
    println!("{} {}", "✗ Error:".bright_red(), full_msg.bright_red());
    if !hint.is_empty() {
        println!("  {} {}", "Tip:".dimmed(), hint.dimmed());
    }
}

fn enhance_error_msg(msg: &str) -> (String, String) {
    let lower = msg.to_lowercase();
    let hint = if lower.contains("insufficient")
        || lower.contains("out of gas")
        || lower.contains("gas required")
    {
        "Get testnet ETH from the Base Sepolia faucet: https://www.coinbase.com/faucets/base-ethereum-goerli-faucet"
    } else if lower.contains("connection")
        || lower.contains("failed to fetch")
        || lower.contains("network")
    {
        "Check your RPC_URL in .env — ensure the endpoint is reachable"
    } else if lower.contains("invalid contract") || lower.contains("invalid CONTRACT_ADDRESS") {
        "Verify CONTRACT_ADDRESS in .env matches your deployed TributeWall"
    } else if lower.contains("invalid private") || lower.contains("invalid PRIVATE_KEY") {
        "Ensure PRIVATE_KEY in .env is a 66-char hex string (0x + 64 hex digits)"
    } else {
        ""
    };
    (hint.to_string(), msg.to_string())
}

pub fn print_count(n: u64, network: &str) {
    let line = format!("🌸 {} tributes permanently on-chain on {}", n, network)
        .cyan()
        .to_string();
    println!("{}", line);
    if n == 0 {
        println!("{}", "Be the first to submit one!".cyan());
    }
}

pub fn print_info(config: &AppConfig) {
    let network_val = config.chain_name();
    let contract_val = config.short_address();
    let wallet_val = config
        .private_key
        .parse::<alloy::primitives::B256>()
        .ok()
        .and_then(|k| alloy::signers::local::PrivateKeySigner::from_bytes(&k).ok())
        .map(|s| s.address().to_checksum(None))
        .map(|a| shorten_address(&a))
        .unwrap_or_else(|| "(unable to derive)".to_string());

    println!("{} {}", "Network:  ".dimmed(), network_val.white());
    println!("{} {}", "Contract: ".dimmed(), contract_val.white());
    println!("{} {}", "Wallet:   ".dimmed(), wallet_val.white());
    println!("{} {}", "RPC:      ".dimmed(), config.rpc_url.white());
}

const EMPTY_QUOTES: &[&str] = &[
    "\"Each time a woman stands up for herself, she stands up for all women.\" — Maya Angelou",
    "\"The most dangerous phrase is 'we've always done it this way.'\" — Grace Hopper",
    "\"There was no choice but to be pioneers.\" — Margaret Hamilton",
];

pub fn print_empty() {
    let idx = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as usize)
        .unwrap_or(0)
        % EMPTY_QUOTES.len();
    println!("{}", "🌸 No tributes found. Be the first!".yellow());
    println!("    {}", EMPTY_QUOTES[idx].dimmed());
}

pub fn shorten_address(addr: &str) -> String {
    if addr.len() < 10 {
        return addr.to_string();
    }
    format!("{}...{}", &addr[..6], &addr[addr.len() - 4..])
}

pub fn format_timestamp(ts: i64) -> String {
    DateTime::<Utc>::from_timestamp_secs(ts)
        .map(|dt| {
            dt.format("%b %e, %Y · %H:%M UTC")
                .to_string()
                .replace("  ", " ")
        })
        .unwrap_or_else(|| "Unknown date".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shorten_address_normal() {
        let addr = "0x1234567890abcdef1234567890abcdef12345678";
        assert_eq!(shorten_address(addr), "0x1234...5678");
    }

    #[test]
    fn test_shorten_address_short_input() {
        assert_eq!(shorten_address("0x123"), "0x123");
        assert_eq!(shorten_address("short"), "short");
    }

    #[test]
    fn test_format_timestamp_known_value() {
        let ts = 1772973120i64;
        let formatted = format_timestamp(ts);
        assert!(formatted.contains("2026"));
        assert!(formatted.contains("UTC"));
    }
}
