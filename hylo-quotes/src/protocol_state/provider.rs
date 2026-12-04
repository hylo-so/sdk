//! State provider trait and implementations
//!
//! Provides abstractions for fetching Hylo protocol state from various sources.

use std::iter::once;
use std::sync::Arc;

use anchor_client::solana_sdk::account::Account;
use anchor_lang::prelude::{Clock, Pubkey};
use anchor_lang::solana_program::sysvar;
use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use hylo_core::error::CoreError;
use hylo_core::exchange_context::LstExchangeContext;
use hylo_core::idl::router::types::ExoEntry;
use hylo_core::pyth::PythOracle;
use hylo_core::solana_clock::SolanaClock;
use hylo_idl::tokens::{Exo, TokenMint, CBBTC, HYPE, ONYC, PST, WETH, ZEC};
use hylo_idl::{pda, with_exo_pairs};
use solana_rpc_client::nonblocking::rpc_client::RpcClient;

use crate::protocol_state::accounts::{decode, decode_clock};
use crate::protocol_state::exo_pair::exo_pair_oracle;
use crate::protocol_state::exo_registry::EXO_ENTRY_PUBKEYS_LEN;
use crate::protocol_state::{
  build_lst_exchange_context, exo_entry_pubkeys, read_exo_entries,
  ExoPairAccounts, ExoPairPubkeys, ExoPairState, ProtocolAccounts,
  ProtocolState,
};

/// Trait for fetching protocol state from a data source
#[async_trait]
pub trait StateProvider<C: SolanaClock>: Send + Sync {
  /// Fetch the current protocol state
  ///
  /// # Errors
  /// Returns error if state fetching fails.
  async fn fetch_state(&self) -> Result<ProtocolState<C>>;
}

#[async_trait]
impl<T: StateProvider<C>, C: SolanaClock> StateProvider<C> for Arc<T> {
  async fn fetch_state(&self) -> Result<ProtocolState<C>> {
    (**self).fetch_state().await
  }
}

/// State provider that fetches protocol state via Solana RPC
pub struct RpcStateProvider {
  rpc_client: Arc<RpcClient>,
}

impl RpcStateProvider {
  /// Creates a state provider over an RPC client.
  #[must_use]
  pub fn new(rpc_client: Arc<RpcClient>) -> Self {
    Self { rpc_client }
  }

  /// Fetch the isolated LST exchange context.
  ///
  /// # Errors
  /// Returns error if the fetch or deserialization fails.
  pub async fn fetch_lst_context(&self) -> Result<LstExchangeContext<Clock>> {
    let pubkeys = ProtocolAccounts::lst_pubkeys();
    let data = self
      .rpc_client
      .get_multiple_accounts(&pubkeys)
      .await
      .context("Failed to fetch LST accounts from RPC")?;
    let (hylo, xsol_mint, sol_usd, clock) = match data.as_slice() {
      [Some(hylo), Some(xsol_mint), Some(sol_usd), Some(clock)] => {
        Ok((hylo, xsol_mint, sol_usd, clock))
      }
      _ => Err(anyhow!("Missing LST account")),
    }?;
    build_lst_exchange_context(
      decode_clock(clock)?,
      &decode(hylo, "Hylo")?,
      &decode(xsol_mint, "XSOL mint")?,
      &decode(sol_usd, "SOL/USD Pyth feed")?,
    )
  }

  /// Fetch the isolated pair state for exo collateral `E`.
  ///
  /// # Errors
  /// Returns error if the fetch or deserialization fails.
  pub async fn fetch_exo_pair<E: Exo + PythOracle>(
    &self,
  ) -> Result<ExoPairState<Clock>> {
    let pubkeys: Vec<Pubkey> = ExoPairPubkeys::derive::<E>()
      .account_keys()
      .into_iter()
      .chain(once(sysvar::clock::ID))
      .collect();
    let data = self
      .rpc_client
      .get_multiple_accounts(&pubkeys)
      .await
      .context("Failed to fetch exo accounts from RPC")?;
    let (clock, pair_accounts) =
      data.split_last().context("Missing exo account")?;
    let raw = ExoPairAccounts::from_fetched(pair_accounts)?;
    let clock = clock.as_ref().context("Missing clock account")?;
    raw.pair_state(&E::EXO_ENTRY, decode_clock(clock)?)
  }

  /// Fetches protocol accounts and every registered exo pair's accounts.
  ///
  /// # Errors
  /// * RPC request, missing account, or deserialization failure
  pub async fn fetch_accounts(&self) -> Result<ProtocolAccounts> {
    let registry_account = self
      .rpc_client
      .get_account(&pda::EXO_REGISTRY)
      .await
      .context("Failed to fetch exo registry from RPC")?;
    let entries = read_exo_entries(&registry_account.data)?;
    let keys = ProtocolAccounts::PUBKEYS
      .into_iter()
      .chain(entries.iter().flat_map(exo_entry_pubkeys))
      .collect::<Vec<_>>();
    let account_data = self
      .rpc_client
      .get_multiple_accounts(&keys)
      .await
      .context("Failed to fetch accounts from RPC")?;
    let (base, exo_data) = account_data
      .split_at_checked(ProtocolAccounts::PUBKEYS.len())
      .context("Missing protocol accounts")?;
    let vaults_and_oracles = self
      .fetch_exo_vaults_and_oracles(&entries, exo_data)
      .await?;
    let exo_accounts = exo_data
      .chunks(EXO_ENTRY_PUBKEYS_LEN)
      .zip(vaults_and_oracles.chunks(2))
      .map(|accounts| match accounts {
        ([exo_pair, levercoin_mint, collateral_mint], [vault, oracle]) => {
          Ok([exo_pair, vault, levercoin_mint, collateral_mint, oracle])
        }
        _ => Err(anyhow!("Missing exo account")),
      })
      .collect::<Result<Vec<_>>>()?;
    let fetched = base
      .iter()
      .chain(exo_accounts.into_iter().flatten())
      .cloned()
      .collect::<Vec<_>>();
    ProtocolAccounts::from_fetched(&fetched)
  }

  async fn fetch_exo_vaults_and_oracles(
    &self,
    entries: &[ExoEntry],
    exo_data: &[Option<Account>],
  ) -> Result<Vec<Option<Account>>> {
    let keys = entries
      .iter()
      .zip(exo_data.chunks(EXO_ENTRY_PUBKEYS_LEN))
      .map(|(entry, accounts)| match accounts {
        [Some(exo_pair), _, Some(collateral_mint)] => Ok([
          pda::exo_vault(entry.collateral_mint, collateral_mint.owner),
          exo_pair_oracle(exo_pair)?,
        ]),
        _ => Err(anyhow!("Missing exo pair or collateral mint")),
      })
      .collect::<Result<Vec<_>>>()?;
    self
      .rpc_client
      .get_multiple_accounts(&keys.concat())
      .await
      .context("Failed to fetch exo vaults and oracles from RPC")
  }
}

macro_rules! exo_pair_dispatch {
  ($(($exo:ident, $lever:ident, $exp:ty)),+ $(,)?) => {
    impl RpcStateProvider {
      /// Fetches pair state for a collateral mint known only at runtime.
      ///
      /// # Errors
      /// * [`CoreError::UnknownExoMint`] if the mint backs no exo pair
      /// * Fetch or deserialization failure
      pub async fn fetch_exo_pair_by_mint(
        &self,
        collateral_mint: Pubkey,
      ) -> Result<ExoPairState<Clock>> {
        match collateral_mint {
          $(<$exo>::MINT => self.fetch_exo_pair::<$exo>().await,)+
          _ => Err(CoreError::UnknownExoMint.into()),
        }
      }
    }
  };
}

with_exo_pairs!(exo_pair_dispatch);

#[async_trait]
impl StateProvider<Clock> for RpcStateProvider {
  async fn fetch_state(&self) -> Result<ProtocolState<Clock>> {
    let accounts = self.fetch_accounts().await?;
    ProtocolState::try_from(&accounts)
  }
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use fix::prelude::*;
  use hylo_core::exchange_context::ExchangeContext;
  use hylo_core::solana_clock::SolanaClock;
  use solana_rpc_client::nonblocking::rpc_client::RpcClient;

  use super::*;

  fn build_test_rpc_client() -> Arc<RpcClient> {
    // Use RPC_URL env var if set, otherwise default to mainnet
    let rpc_url = std::env::var("RPC_URL")
      .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    Arc::new(RpcClient::new(rpc_url))
  }

  #[tokio::test]
  #[ignore = "requires the exo registry router on mainnet"]
  async fn test_fetch_state() -> Result<()> {
    let rpc_client = build_test_rpc_client();
    let provider = RpcStateProvider::new(rpc_client);
    let state = provider.fetch_state().await?;

    // Verify timestamp is set and matches clock
    assert!(state.fetched_at > 0);
    let clock_timestamp = state.exchange_context.clock.unix_timestamp();
    assert_eq!(state.fetched_at, clock_timestamp);

    // Verify exchange context has valid data
    assert!(state.exchange_context.total_collateral() > UFix64::zero());
    assert!(state
      .exchange_context
      .collateral_ratio()
      .at_least(UFix64::one()));
    assert!(
      state.exchange_context.collateral_usd_price().lower > UFix64::zero()
    );
    assert!(
      state.exchange_context.collateral_usd_price().upper
        >= state.exchange_context.collateral_usd_price().lower
    );

    // Verify mint accounts have valid data
    assert!(state.hyusd_mint.decimals > 0);
    assert!(state.xsol_mint.decimals > 0);
    assert!(state.shyusd_mint.decimals > 0);

    // Verify clock has reasonable values (slot is u64, so just check it's set)
    assert!(state.exchange_context.clock.slot() > 0);
    Ok(())
  }
}
