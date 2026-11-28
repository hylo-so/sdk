use crate::borrow_rate::BorrowRateCurveConfig;
use crate::fees::controller::{FeePair, LevercoinFees, StablecoinFees};
use crate::limiter::deposit::DepositLimiter;
use crate::limiter::withdraw::WithdrawalLimiter;
use crate::lst::sol_price::LstSolPrice;
use crate::lst::total_sol_cache::TotalSolCache;
use crate::par_tolerance::ParTolerance;
use crate::rebalance::mode::RebalanceScheme;
use crate::rebalance::pnl::{RebalancePnl, RebalancePnlValue};
use crate::rebalance::pool_drawdown::PoolDrawdown;
use crate::rebalance::pricing::RebalanceCurveConfig;
use crate::slippage_config::SlippageConfig;
use crate::virtual_stablecoin::VirtualStablecoin;
use crate::yields::{HarvestCache, YieldHarvestConfig};

impl From<hylo_idl::exchange::types::LstSolPrice> for LstSolPrice {
  fn from(idl: hylo_idl::exchange::types::LstSolPrice) -> Self {
    LstSolPrice::new(idl.price.into(), idl.epoch)
  }
}

impl From<hylo_idl::exchange::types::StablecoinFees> for StablecoinFees {
  fn from(idl: hylo_idl::exchange::types::StablecoinFees) -> StablecoinFees {
    StablecoinFees::new(idl.zone_1.into(), idl.zone_2.into())
  }
}

impl From<hylo_idl::exchange::types::RebalanceScheme> for RebalanceScheme {
  fn from(idl: hylo_idl::exchange::types::RebalanceScheme) -> RebalanceScheme {
    match idl {
      hylo_idl::exchange::types::RebalanceScheme::Wide => RebalanceScheme::Wide,
      hylo_idl::exchange::types::RebalanceScheme::Medium => {
        RebalanceScheme::Medium
      }
      hylo_idl::exchange::types::RebalanceScheme::Narrow => {
        RebalanceScheme::Narrow
      }
      hylo_idl::exchange::types::RebalanceScheme::UltraNarrow => {
        RebalanceScheme::UltraNarrow
      }
    }
  }
}

impl From<hylo_idl::exchange::types::LevercoinFees> for LevercoinFees {
  fn from(idl: hylo_idl::exchange::types::LevercoinFees) -> Self {
    LevercoinFees::new(
      idl.normal.into(),
      idl.sell_zone_1.into(),
      idl.sell_zone_2.into(),
    )
  }
}

impl From<hylo_idl::exchange::types::FeePair> for FeePair {
  fn from(idl: hylo_idl::exchange::types::FeePair) -> FeePair {
    FeePair::new(idl.mint.into(), idl.redeem.into())
  }
}

impl From<hylo_idl::exchange::types::TotalSolCache> for TotalSolCache {
  fn from(idl: hylo_idl::exchange::types::TotalSolCache) -> TotalSolCache {
    TotalSolCache {
      current_update_epoch: idl.current_update_epoch,
      total_sol: idl.total_sol.into(),
    }
  }
}

impl From<hylo_idl::exchange::types::YieldHarvestConfig>
  for YieldHarvestConfig
{
  fn from(idl: hylo_idl::exchange::types::YieldHarvestConfig) -> Self {
    YieldHarvestConfig {
      ceil_mult: idl.ceil_mult.into(),
      fee: idl.fee.into(),
    }
  }
}

impl From<hylo_idl::exchange::types::HarvestCache> for HarvestCache {
  fn from(idl: hylo_idl::exchange::types::HarvestCache) -> Self {
    HarvestCache {
      epoch: idl.epoch,
      stability_pool_cap: idl.stability_pool_cap.into(),
      stablecoin_to_pool: idl.stablecoin_to_pool.into(),
    }
  }
}

impl From<hylo_idl::exchange::types::VirtualStablecoin> for VirtualStablecoin {
  fn from(
    idl: hylo_idl::exchange::types::VirtualStablecoin,
  ) -> VirtualStablecoin {
    VirtualStablecoin {
      supply: idl.supply.into(),
    }
  }
}

impl From<hylo_idl::earn_pool::types::VirtualStablecoin> for VirtualStablecoin {
  fn from(
    idl: hylo_idl::earn_pool::types::VirtualStablecoin,
  ) -> VirtualStablecoin {
    VirtualStablecoin {
      supply: idl.supply.into(),
    }
  }
}

impl From<hylo_idl::exchange::types::ParTolerance> for ParTolerance {
  fn from(idl: hylo_idl::exchange::types::ParTolerance) -> ParTolerance {
    ParTolerance {
      tolerance: idl.tolerance.into(),
    }
  }
}

impl From<hylo_idl::exchange::types::PoolDrawdown> for PoolDrawdown {
  fn from(idl: hylo_idl::exchange::types::PoolDrawdown) -> PoolDrawdown {
    PoolDrawdown::new(idl.ledger.into())
  }
}

impl From<hylo_idl::exchange::types::BorrowRateCurveConfig>
  for BorrowRateCurveConfig
{
  fn from(
    idl: hylo_idl::exchange::types::BorrowRateCurveConfig,
  ) -> BorrowRateCurveConfig {
    BorrowRateCurveConfig::new(idl.floor_rate.into(), idl.ceil_rate.into())
  }
}

impl From<hylo_idl::exchange::types::RebalanceCurveConfig>
  for RebalanceCurveConfig
{
  fn from(
    idl: hylo_idl::exchange::types::RebalanceCurveConfig,
  ) -> RebalanceCurveConfig {
    RebalanceCurveConfig::new(idl.floor_pct.into(), idl.ceil_pct.into())
  }
}

impl From<hylo_idl::exchange::types::RebalancePnlValue> for RebalancePnlValue {
  fn from(
    idl: hylo_idl::exchange::types::RebalancePnlValue,
  ) -> RebalancePnlValue {
    match idl {
      hylo_idl::exchange::types::RebalancePnlValue::Profit(profit) => {
        RebalancePnlValue::Profit(profit.into())
      }
      hylo_idl::exchange::types::RebalancePnlValue::Loss(loss) => {
        RebalancePnlValue::Loss(loss.into())
      }
      hylo_idl::exchange::types::RebalancePnlValue::NoChange => {
        RebalancePnlValue::NoChange
      }
    }
  }
}

impl From<RebalancePnlValue> for hylo_idl::exchange::types::RebalancePnlValue {
  fn from(val: RebalancePnlValue) -> Self {
    match val {
      RebalancePnlValue::Profit(profit) => {
        hylo_idl::exchange::types::RebalancePnlValue::Profit(profit.into())
      }
      RebalancePnlValue::Loss(loss) => {
        hylo_idl::exchange::types::RebalancePnlValue::Loss(loss.into())
      }
      RebalancePnlValue::NoChange => {
        hylo_idl::exchange::types::RebalancePnlValue::NoChange
      }
    }
  }
}

impl From<RebalancePnl> for hylo_idl::exchange::types::RebalancePnlValue {
  fn from(pnl: RebalancePnl) -> Self {
    RebalancePnlValue::from(pnl).into()
  }
}

impl From<SlippageConfig> for hylo_idl::exchange::types::SlippageConfig {
  fn from(val: SlippageConfig) -> Self {
    hylo_idl::exchange::types::SlippageConfig {
      expected_token_out: val.expected_token_out.into(),
      slippage_tolerance: val.slippage_tolerance.into(),
    }
  }
}

impl From<SlippageConfig> for hylo_idl::router::types::SlippageConfig {
  fn from(val: SlippageConfig) -> Self {
    let exchange_sc: hylo_idl::exchange::types::SlippageConfig = val.into();
    exchange_sc.into()
  }
}

impl From<SlippageConfig> for hylo_idl::earn_pool::types::SlippageConfig {
  fn from(val: SlippageConfig) -> Self {
    let exchange_sc: hylo_idl::exchange::types::SlippageConfig = val.into();
    exchange_sc.into()
  }
}

impl From<hylo_idl::earn_pool::types::DepositLimiter> for DepositLimiter {
  fn from(idl: hylo_idl::earn_pool::types::DepositLimiter) -> DepositLimiter {
    DepositLimiter::new(idl.limit.into())
  }
}

impl From<hylo_idl::earn_pool::types::WithdrawalLimiter> for WithdrawalLimiter {
  fn from(
    idl: hylo_idl::earn_pool::types::WithdrawalLimiter,
  ) -> WithdrawalLimiter {
    WithdrawalLimiter::new(
      idl.limit.into(),
      idl.withdrawal_ledger.into(),
      idl.epoch,
    )
  }
}

impl From<FeePair> for hylo_idl::exchange::types::FeePair {
  fn from(val: FeePair) -> Self {
    hylo_idl::exchange::types::FeePair {
      mint: val.mint.into(),
      redeem: val.redeem.into(),
    }
  }
}

impl From<StablecoinFees> for hylo_idl::exchange::types::StablecoinFees {
  fn from(val: StablecoinFees) -> Self {
    hylo_idl::exchange::types::StablecoinFees {
      zone_1: val.zone_1.into(),
      zone_2: val.zone_2.into(),
    }
  }
}

impl From<RebalanceScheme> for hylo_idl::exchange::types::RebalanceScheme {
  fn from(val: RebalanceScheme) -> Self {
    match val {
      RebalanceScheme::Wide => hylo_idl::exchange::types::RebalanceScheme::Wide,
      RebalanceScheme::Medium => {
        hylo_idl::exchange::types::RebalanceScheme::Medium
      }
      RebalanceScheme::Narrow => {
        hylo_idl::exchange::types::RebalanceScheme::Narrow
      }
      RebalanceScheme::UltraNarrow => {
        hylo_idl::exchange::types::RebalanceScheme::UltraNarrow
      }
    }
  }
}

impl From<LevercoinFees> for hylo_idl::exchange::types::LevercoinFees {
  fn from(val: LevercoinFees) -> Self {
    hylo_idl::exchange::types::LevercoinFees {
      normal: val.normal.into(),
      sell_zone_1: val.sell_zone_1.into(),
      sell_zone_2: val.sell_zone_2.into(),
    }
  }
}

impl From<YieldHarvestConfig>
  for hylo_idl::exchange::types::YieldHarvestConfig
{
  fn from(val: YieldHarvestConfig) -> Self {
    hylo_idl::exchange::types::YieldHarvestConfig {
      ceil_mult: val.ceil_mult.into(),
      fee: val.fee.into(),
    }
  }
}

impl From<RebalanceCurveConfig>
  for hylo_idl::exchange::types::RebalanceCurveConfig
{
  fn from(val: RebalanceCurveConfig) -> Self {
    hylo_idl::exchange::types::RebalanceCurveConfig {
      floor_pct: val.floor_pct.into(),
      ceil_pct: val.ceil_pct.into(),
    }
  }
}

impl From<BorrowRateCurveConfig>
  for hylo_idl::exchange::types::BorrowRateCurveConfig
{
  fn from(val: BorrowRateCurveConfig) -> Self {
    hylo_idl::exchange::types::BorrowRateCurveConfig {
      floor_rate: val.floor_rate.into(),
      ceil_rate: val.ceil_rate.into(),
    }
  }
}
