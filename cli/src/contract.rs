//! TributeWall contract client using alloy.

use crate::config::AppConfig;
use alloy::{
    primitives::{Address, B256, U256},
    providers::{Provider, ProviderBuilder},
    signers::local::PrivateKeySigner,
    sol,
};
use eyre::WrapErr;

sol!(
    #[allow(missing_docs)]
    #[sol(rpc)]
    TributeWall,
    "abi/TributeWall.json"
);

#[derive(Debug, Clone)]
pub struct TributeData {
    pub id: u64,
    pub submitter: String,
    pub honoree: String,
    pub message: String,
    pub timestamp: i64,
}

pub struct TributeClient {
    contract:
        TributeWall::TributeWallInstance<alloy::providers::DynProvider<alloy::network::Ethereum>>,
}

impl TributeClient {
    pub async fn new(config: &AppConfig) -> eyre::Result<Self> {
        let key = config
            .private_key
            .parse::<B256>()
            .wrap_err("invalid PRIVATE_KEY hex")?;
        let signer = PrivateKeySigner::from_bytes(&key)
            .map_err(|e| eyre::eyre!("invalid PRIVATE_KEY: {}", e))?;

        let provider = ProviderBuilder::new()
            .wallet(signer)
            .connect_http(config.rpc_url.parse().wrap_err("invalid RPC_URL")?)
            .erased();

        let address = config
            .contract_address
            .parse::<Address>()
            .wrap_err("invalid CONTRACT_ADDRESS")?;

        let contract = TributeWall::new(address, provider);

        Ok(Self { contract })
    }

    pub async fn submit(&self, honoree: &str, message: &str) -> eyre::Result<String> {
        let pending = self
            .contract
            .submitTribute(honoree.to_string(), message.to_string())
            .send()
            .await
            .wrap_err("failed to send submitTribute tx")?;

        let receipt = pending
            .watch()
            .await
            .wrap_err("failed to wait for tx confirmation")?;

        Ok(format!("0x{:x}", receipt))
    }

    pub async fn get_all(&self, limit: u64, reverse: bool) -> eyre::Result<Vec<TributeData>> {
        let count = self
            .contract
            .getTributeCount()
            .call()
            .await
            .wrap_err("failed to call getTributeCount")?;
        let count = count.to::<u64>();

        let take = count.min(limit);
        let indices: Vec<u64> = if reverse {
            (0..count).rev().take(take as usize).collect()
        } else {
            (0..take).collect()
        };

        let mut tributes = Vec::with_capacity(indices.len());
        for id in indices {
            let raw = self
                .contract
                .getTribute(U256::from(id))
                .call()
                .await
                .wrap_err_with(|| format!("failed to call getTribute({})", id))?;
            tributes.push(Self::map_tribute(id, raw));
        }

        Ok(tributes)
    }

    pub async fn count(&self) -> eyre::Result<u64> {
        let count = self
            .contract
            .getTributeCount()
            .call()
            .await
            .wrap_err("failed to call getTributeCount")?;
        Ok(count.to::<u64>())
    }

    pub async fn get_by_address(&self, address: &str) -> eyre::Result<Vec<TributeData>> {
        let addr = address
            .parse::<Address>()
            .wrap_err_with(|| format!("invalid address: {}", address))?;

        let tributes = self
            .contract
            .getTributesBySubmitter(addr)
            .call()
            .await
            .wrap_err("failed to call getTributesBySubmitter")?;

        Ok(tributes
            .into_iter()
            .enumerate()
            .map(|(i, raw)| Self::map_tribute(i as u64, raw))
            .collect())
    }

    fn map_tribute(id: u64, raw: TributeWall::Tribute) -> TributeData {
        TributeData {
            id,
            submitter: raw.submitter.to_checksum(None),
            honoree: raw.honoree,
            message: raw.message,
            timestamp: raw.timestamp.to::<i64>(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires testnet .env"]
    async fn test_submit_and_read_back() {
        let config = AppConfig::load().expect("load config");
        let client = TributeClient::new(&config).await.expect("create client");

        let honoree = "Test Honoree";
        let message = "Test message for integration";

        let tx_hash = client.submit(honoree, message).await.expect("submit");
        assert!(tx_hash.starts_with("0x"));

        let count = client.count().await.expect("count");
        assert!(count > 0);

        let tributes = client.get_all(count, true).await.expect("get_all");
        let last = tributes.first().expect("at least one tribute");
        assert_eq!(last.honoree, honoree);
        assert_eq!(last.message, message);
    }
}
