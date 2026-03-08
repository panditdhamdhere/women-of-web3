use eyre::eyre;
use std::env;

pub struct AppConfig {
    pub private_key: String,
    pub rpc_url: String,
    pub contract_address: String,
}

impl AppConfig {
    /// Load configuration from environment variables.
    /// Validates all required fields and returns descriptive errors on failure.
    pub fn load() -> eyre::Result<Self> {
        dotenv::dotenv().ok();

        let private_key = env::var("PRIVATE_KEY").map_err(|_| eyre!("PRIVATE_KEY is not set"))?;
        Self::validate_private_key(&private_key)?;

        let rpc_url = env::var("RPC_URL").map_err(|_| eyre!("RPC_URL is not set"))?;
        Self::validate_rpc_url(&rpc_url)?;

        let contract_address =
            env::var("CONTRACT_ADDRESS").map_err(|_| eyre!("CONTRACT_ADDRESS is not set"))?;
        Self::validate_contract_address(&contract_address)?;

        Ok(Self {
            private_key,
            rpc_url,
            contract_address,
        })
    }

    fn validate_private_key(s: &str) -> eyre::Result<()> {
        if s.is_empty() {
            return Err(eyre!("PRIVATE_KEY must not be empty"));
        }
        if !s.starts_with("0x") {
            return Err(eyre!("PRIVATE_KEY must start with '0x'"));
        }
        if s.len() != 66 {
            return Err(eyre!(
                "PRIVATE_KEY must be exactly 66 characters (got {})",
                s.len()
            ));
        }
        Ok(())
    }

    fn validate_rpc_url(s: &str) -> eyre::Result<()> {
        if s.is_empty() {
            return Err(eyre!("RPC_URL must not be empty"));
        }
        if !s.starts_with("http") {
            return Err(eyre!("RPC_URL must start with 'http'"));
        }
        Ok(())
    }

    fn validate_contract_address(s: &str) -> eyre::Result<()> {
        if s.is_empty() {
            return Err(eyre!("CONTRACT_ADDRESS must not be empty"));
        }
        if !s.starts_with("0x") {
            return Err(eyre!("CONTRACT_ADDRESS must start with '0x'"));
        }
        if s.len() != 42 {
            return Err(eyre!(
                "CONTRACT_ADDRESS must be exactly 42 characters (got {})",
                s.len()
            ));
        }
        Ok(())
    }

    /// Returns a shortened display format for the contract address.
    /// Example: "0xABCD...1234"
    pub fn short_address(&self) -> String {
        let addr = &self.contract_address;
        if addr.len() < 10 {
            return addr.clone();
        }
        format!("{}...{}", &addr[..6], &addr[addr.len() - 4..])
    }

    /// Returns a human-readable chain name based on the RPC URL.
    pub fn chain_name(&self) -> &str {
        if self.rpc_url.contains("sepolia") {
            "Base Sepolia Testnet"
        } else if self.rpc_url.contains("mainnet") {
            "Base Mainnet"
        } else {
            "Unknown Network"
        }
    }

    /// Returns BaseScan explorer base URL for the configured chain.
    pub fn explorer_base_url(&self) -> &str {
        if self.rpc_url.contains("sepolia") {
            "https://sepolia.basescan.org"
        } else {
            "https://basescan.org"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_address() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: String::new(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.short_address(), "0x1234...7890");
    }

    #[test]
    fn test_load_fails_without_env() {
        // Run from temp dir so dotenv finds no .env (otherwise .env would supply values)
        let orig = env::current_dir().unwrap();
        let tmp = std::env::temp_dir();
        let _ = env::set_current_dir(&tmp);
        env::remove_var("PRIVATE_KEY");
        env::remove_var("RPC_URL");
        env::remove_var("CONTRACT_ADDRESS");
        let result = AppConfig::load().is_err();
        let _ = env::set_current_dir(&orig);
        assert!(
            result,
            "load should fail when required env vars are missing"
        );
    }

    #[test]
    fn test_chain_name_sepolia() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: "https://sepolia.base.org".to_string(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.chain_name(), "Base Sepolia Testnet");
    }

    #[test]
    fn test_chain_name_mainnet() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: "https://mainnet.base.org".to_string(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.chain_name(), "Base Mainnet");
    }

    #[test]
    fn test_chain_name_unknown() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: "https://localhost:8545".to_string(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.chain_name(), "Unknown Network");
    }

    #[test]
    fn test_explorer_base_url_sepolia() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: "https://sepolia.base.org".to_string(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.explorer_base_url(), "https://sepolia.basescan.org");
    }

    #[test]
    fn test_explorer_base_url_mainnet() {
        let config = AppConfig {
            private_key: String::new(),
            rpc_url: "https://mainnet.base.org".to_string(),
            contract_address: "0x1234567890123456789012345678901234567890".to_string(),
        };
        assert_eq!(config.explorer_base_url(), "https://basescan.org");
    }
}
