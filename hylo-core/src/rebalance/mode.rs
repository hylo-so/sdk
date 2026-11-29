use std::fmt::{Display, Formatter};
use std::ops::{Bound, Range, RangeBounds};

use anchor_lang::prelude::{
  borsh, AnchorDeserialize, AnchorSerialize, InitSpace,
};
use fix::prelude::*;

use crate::collateral_ratio::{CollateralRatio, CR};
use crate::error::CoreError;
use crate::error::CoreError::RangeUnexpectedBound;
#[cfg(feature = "offchain")]
use crate::rebalance::math::midpoint;

#[derive(
  Debug,
  Clone,
  Copy,
  PartialEq,
  Eq,
  PartialOrd,
  Ord,
  AnchorSerialize,
  AnchorDeserialize,
  InitSpace,
)]
pub enum RebalanceMode {
  Depeg,
  SellZone2,
  SellZone1,
  Neutral,
  BuyZone1,
  BuyZone2,
}

impl Display for RebalanceMode {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      RebalanceMode::Depeg => f.write_str("Depeg"),
      RebalanceMode::SellZone2 => f.write_str("SellZone2"),
      RebalanceMode::SellZone1 => f.write_str("SellZone1"),
      RebalanceMode::Neutral => f.write_str("Neutral"),
      RebalanceMode::BuyZone1 => f.write_str("BuyZone1"),
      RebalanceMode::BuyZone2 => f.write_str("BuyZone2"),
    }
  }
}

#[derive(
  Debug,
  Clone,
  Copy,
  PartialEq,
  Eq,
  AnchorSerialize,
  AnchorDeserialize,
  InitSpace,
  Default,
)]
pub enum RebalanceScheme {
  #[default]
  Wide,
  Medium,
  Narrow,
  UltraNarrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrRange {
  start: Bound<UFix64<N9>>,
  end: Bound<UFix64<N9>>,
}

impl CrRange {
  #[must_use]
  pub const fn new(
    start: Bound<UFix64<N9>>,
    end: Bound<UFix64<N9>>,
  ) -> CrRange {
    CrRange { start, end }
  }

  pub fn start(&self) -> Result<UFix64<N9>, CoreError> {
    match self.start {
      Bound::Included(start) => Ok(start),
      Bound::Excluded(_) | Bound::Unbounded => Err(RangeUnexpectedBound),
    }
  }

  pub fn end(&self) -> Result<UFix64<N9>, CoreError> {
    match self.end {
      Bound::Excluded(end) => Ok(end),
      Bound::Included(_) | Bound::Unbounded => Err(RangeUnexpectedBound),
    }
  }
}

impl RangeBounds<UFix64<N9>> for CrRange {
  fn start_bound(&self) -> Bound<&UFix64<N9>> {
    self.start.as_ref()
  }

  fn end_bound(&self) -> Bound<&UFix64<N9>> {
    self.end.as_ref()
  }
}

impl RebalanceMode {
  pub const ALL: [RebalanceMode; 6] = [
    RebalanceMode::Depeg,
    RebalanceMode::SellZone2,
    RebalanceMode::SellZone1,
    RebalanceMode::Neutral,
    RebalanceMode::BuyZone1,
    RebalanceMode::BuyZone2,
  ];
}

impl RebalanceScheme {
  pub const ALL: [RebalanceScheme; 4] = [
    RebalanceScheme::Wide,
    RebalanceScheme::Medium,
    RebalanceScheme::Narrow,
    RebalanceScheme::UltraNarrow,
  ];

  /// Collateral ratios in the Neutral range.
  #[must_use]
  pub const fn neutral_range(self) -> Range<UFix64<N9>> {
    match self {
      RebalanceScheme::Wide => {
        UFix64::constant(1_350_000_000)..UFix64::constant(1_650_000_000)
      }
      RebalanceScheme::Medium => {
        UFix64::constant(1_400_000_000)..UFix64::constant(1_600_000_000)
      }
      RebalanceScheme::Narrow => {
        UFix64::constant(1_450_000_000)..UFix64::constant(1_550_000_000)
      }
      RebalanceScheme::UltraNarrow => {
        UFix64::constant(1_490_000_000)..UFix64::constant(1_510_000_000)
      }
    }
  }

  /// Lowest collateral ratio in the Neutral range.
  #[must_use]
  pub const fn neutral_start(self) -> UFix64<N9> {
    self.neutral_range().start
  }

  /// Collateral ratio at which the Neutral range ends, exclusive.
  #[must_use]
  pub const fn neutral_end(self) -> UFix64<N9> {
    self.neutral_range().end
  }

  #[must_use]
  pub const fn active_range(self, mode: RebalanceMode) -> CrRange {
    match mode {
      RebalanceMode::Depeg => CrRange::new(
        Bound::Included(UFix64::constant(0)),
        Bound::Excluded(UFix64::constant(1_000_000_000)),
      ),
      RebalanceMode::SellZone2 => CrRange::new(
        Bound::Included(UFix64::constant(1_000_000_000)),
        Bound::Excluded(UFix64::constant(1_200_000_000)),
      ),
      RebalanceMode::SellZone1 => CrRange::new(
        Bound::Included(UFix64::constant(1_200_000_000)),
        Bound::Excluded(self.neutral_start()),
      ),
      RebalanceMode::Neutral => CrRange::new(
        Bound::Included(self.neutral_start()),
        Bound::Excluded(self.neutral_end()),
      ),
      RebalanceMode::BuyZone1 => CrRange::new(
        Bound::Included(self.neutral_end()),
        Bound::Excluded(UFix64::constant(1_750_000_000)),
      ),
      RebalanceMode::BuyZone2 => CrRange::new(
        Bound::Included(UFix64::constant(1_750_000_000)),
        Bound::Unbounded,
      ),
    }
  }

  #[must_use]
  pub fn mode_at(self, cr: CollateralRatio) -> RebalanceMode {
    match cr {
      CR::Infinite => RebalanceMode::BuyZone2,
      CR::Finite(cr) => [
        RebalanceMode::Depeg,
        RebalanceMode::SellZone2,
        RebalanceMode::SellZone1,
        RebalanceMode::Neutral,
        RebalanceMode::BuyZone1,
      ]
      .into_iter()
      .find(|mode| self.active_range(*mode).contains(&cr))
      .unwrap_or(RebalanceMode::BuyZone2),
    }
  }

  /// Midpoint of the collateral ratio range for `mode`.
  ///
  /// # Errors
  /// * Range for `mode` has no upper bound
  #[cfg(feature = "offchain")]
  pub fn mid_cr(self, mode: RebalanceMode) -> Result<UFix64<N9>, CoreError> {
    let range = self.active_range(mode);
    midpoint(range.start()?, range.end()?).ok_or(RangeUnexpectedBound)
  }
}

#[cfg(test)]
mod tests {
  use RebalanceMode::*;

  use super::*;
  use crate::collateral_ratio::CR;

  #[test]
  fn mode_ordering() {
    assert!(Depeg < SellZone2);
    assert!(SellZone2 < SellZone1);
    assert!(SellZone1 < Neutral);
    assert!(Neutral < BuyZone1);
    assert!(BuyZone1 < BuyZone2);
  }

  #[test]
  fn ranges_are_contiguous() {
    RebalanceScheme::ALL.iter().for_each(|scheme| {
      RebalanceMode::ALL
        .iter()
        .zip(RebalanceMode::ALL.iter().skip(1))
        .for_each(|(lower, upper)| {
          assert_eq!(
            scheme.active_range(*lower).end(),
            scheme.active_range(*upper).start(),
            "{scheme:?}: {lower:?} -> {upper:?}",
          );
        });
      assert_eq!(scheme.active_range(Depeg).start(), Ok(UFix64::zero()));
      assert_eq!(
        scheme.active_range(BuyZone2).end(),
        Err(RangeUnexpectedBound),
      );
    });
  }

  #[test]
  fn mode_start_inclusive() {
    RebalanceScheme::ALL.iter().for_each(|scheme| {
      RebalanceMode::ALL.iter().for_each(|mode| {
        assert_eq!(
          scheme
            .active_range(*mode)
            .start()
            .map(|cr| scheme.mode_at(CR::Finite(cr))),
          Ok(*mode),
        );
      });
    });
  }

  #[test]
  fn mode_extremes() {
    RebalanceScheme::ALL.iter().for_each(|scheme| {
      assert_eq!(scheme.mode_at(CR::Finite(UFix64::zero())), Depeg);
      assert_eq!(scheme.mode_at(CR::Infinite), BuyZone2);
    });
  }

  #[test]
  fn narrow_moves_neutral_edges() {
    let narrow = RebalanceScheme::Narrow;
    let cr = |bits| CR::Finite(UFix64::constant(bits));
    assert_eq!(narrow.mode_at(cr(1_449_999_999)), SellZone1);
    assert_eq!(narrow.mode_at(cr(1_450_000_000)), Neutral);
    assert_eq!(narrow.mode_at(cr(1_549_999_999)), Neutral);
    assert_eq!(narrow.mode_at(cr(1_550_000_000)), BuyZone1);
  }

  #[test]
  fn medium_moves_neutral_edges() {
    let medium = RebalanceScheme::Medium;
    let cr = |bits| CR::Finite(UFix64::constant(bits));
    assert_eq!(medium.mode_at(cr(1_399_999_999)), SellZone1);
    assert_eq!(medium.mode_at(cr(1_400_000_000)), Neutral);
    assert_eq!(medium.mode_at(cr(1_599_999_999)), Neutral);
    assert_eq!(medium.mode_at(cr(1_600_000_000)), BuyZone1);
  }

  #[test]
  fn ultra_narrow_moves_neutral_edges() {
    let ultra_narrow = RebalanceScheme::UltraNarrow;
    let cr = |bits| CR::Finite(UFix64::constant(bits));
    assert_eq!(ultra_narrow.mode_at(cr(1_489_999_999)), SellZone1);
    assert_eq!(ultra_narrow.mode_at(cr(1_490_000_000)), Neutral);
    assert_eq!(ultra_narrow.mode_at(cr(1_509_999_999)), Neutral);
    assert_eq!(ultra_narrow.mode_at(cr(1_510_000_000)), BuyZone1);
  }

  #[test]
  fn active_range_is_half_open() {
    let r = RebalanceScheme::Wide.active_range(SellZone1);
    assert_eq!(r.start(), Ok(UFix64::constant(1_200_000_000)));
    assert_eq!(r.end(), Ok(UFix64::constant(1_350_000_000)));
    assert!(r.contains(&UFix64::constant(1_200_000_000)));
    assert!(r.contains(&UFix64::constant(1_349_999_999)));
    assert!(!r.contains(&UFix64::constant(1_350_000_000)));
  }
}

#[cfg(kani)]
mod proofs {
  use std::ops::RangeBounds;

  use fix::prelude::*;

  use crate::collateral_ratio::CR;
  use crate::kani_generators::any_ufix64;
  use crate::rebalance::mode::{RebalanceMode, RebalanceScheme};

  /// `mode_at(cr)` returns a mode whose `active_range` contains `cr`.
  #[kani::proof]
  fn mode_contains_input() {
    let index =
      kani::any_where(|index: &usize| *index < RebalanceScheme::ALL.len());
    let scheme = RebalanceScheme::ALL[index];
    let cr: UFix64<N9> = any_ufix64();
    let mode = scheme.mode_at(CR::Finite(cr));
    assert!(scheme.active_range(mode).contains(&cr));
  }

  /// Exactly one mode's `active_range` contains any given `cr` (partition).
  #[kani::proof]
  fn mode_zones_disjoint() {
    let index =
      kani::any_where(|index: &usize| *index < RebalanceScheme::ALL.len());
    let scheme = RebalanceScheme::ALL[index];
    let cr: UFix64<N9> = any_ufix64();
    let count = RebalanceMode::ALL
      .iter()
      .filter(|m| scheme.active_range(**m).contains(&cr))
      .count();
    assert_eq!(count, 1);
  }
}
