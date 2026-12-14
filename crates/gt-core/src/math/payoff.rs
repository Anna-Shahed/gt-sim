
use serde::{Deserialize, Serialize};

use crate::error::MathError;
use crate::math::scalar::ensure_finite;

/// Represents a finite numerical payoff.
///
/// Payoffs can be positive, negative or zero.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Payoff(f64);

impl Payoff {
    /// Creates a payoff from a finite numerical value.
    pub fn new(value: f64) -> Result<Self, MathError> {
        ensure_finite(value, "payoff")?;

        Ok(Self(value))
    }

    /// Returns the underlying numerical payoff.
    pub fn value(self) -> f64 {
        self.0
    }

    /// Returns a zero payoff.
    pub const fn zero() -> Self {
        Self(0.0)
    }

    /// Adds another payoff.
    pub fn add(self, other: Self) -> Result<Self, MathError> {
        Self::new(self.0 + other.0)
    }

    /// Subtracts another payoff.
    pub fn subtract(self, other: Self) -> Result<Self, MathError> {
        Self::new(self.0 - other.0)
    }

    /// Multiplies the payoff by a finite scalar.
    pub fn scale(self, scalar: f64) -> Result<Self, MathError> {
        ensure_finite(scalar, "payoff scale")?;

        Self::new(self.0 * scalar)
    }

    /// Returns the absolute value of the payoff.
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }
}

impl From<Payoff> for f64 {
    fn from(payoff: Payoff) -> Self {
        payoff.value()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payoff_creation_works() {
        let payoff = Payoff::new(10.5).unwrap();

        assert_eq!(payoff.value(), 10.5);
    }

    #[test]
    fn negative_payoffs_are_valid() {
        let payoff = Payoff::new(-5.0).unwrap();

        assert_eq!(payoff.value(), -5.0);
    }

    #[test]
    fn non_finite_payoffs_are_rejected() {
        assert!(Payoff::new(f64::NAN).is_err());
        assert!(Payoff::new(f64::INFINITY).is_err());
    }

    #[test]
    fn payoff_addition_is_correct() {
        let first = Payoff::new(10.0).unwrap();
        let second = Payoff::new(5.0).unwrap();

        assert_eq!(first.add(second).unwrap().value(), 15.0);
    }

    #[test]
    fn payoff_subtraction_is_correct() {
        let first = Payoff::new(10.0).unwrap();
        let second = Payoff::new(15.0).unwrap();

        assert_eq!(first.subtract(second).unwrap().value(), -5.0);
    }

    #[test]
    fn payoff_scaling_is_correct() {
        let payoff = Payoff::new(5.0).unwrap();

        assert_eq!(payoff.scale(3.0).unwrap().value(), 15.0);
    }

    #[test]
    fn payoff_overflow_is_rejected() {
        let payoff = Payoff::new(f64::MAX).unwrap();

        assert!(payoff.scale(2.0).is_err());
    }
}
