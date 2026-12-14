
use crate::error::MathError;

/// Default absolute tolerance for numerical comparisons.
pub const DEFAULT_TOLERANCE: f64 = 1e-9;

/// Checks whether a numerical value is finite.
///
/// Returns an error for NaN or positive/negative infinity.
pub fn ensure_finite(
    value: f64,
    context: &'static str,
) -> Result<(), MathError> {
    if !value.is_finite() {
        return Err(MathError::NonFiniteValue {
            context,
            value,
        });
    }

    Ok(())
}

/// Checks whether a tolerance is valid.
///
/// A tolerance must be finite and non-negative.
pub fn validate_tolerance(tolerance: f64) -> Result<(), MathError> {
    if !tolerance.is_finite() || tolerance < 0.0 {
        return Err(MathError::InvalidTolerance);
    }

    Ok(())
}

/// Determines whether two finite values are approximately equal.
///
/// Uses absolute error:
///
/// |a - b| <= tolerance
pub fn approximately_equal(
    a: f64,
    b: f64,
    tolerance: f64,
) -> Result<bool, MathError> {
    ensure_finite(a, "first value")?;
    ensure_finite(b, "second value")?;
    validate_tolerance(tolerance)?;

    Ok((a - b).abs() <= tolerance)
}

/// Returns the absolute difference between two finite values.
pub fn absolute_difference(
    a: f64,
    b: f64,
) -> Result<f64, MathError> {
    ensure_finite(a, "first value")?;
    ensure_finite(b, "second value")?;

    Ok((a - b).abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approximately_equal_values_are_detected() {
        assert!(
            approximately_equal(
                1.0,
                1.0 + 1e-10,
                DEFAULT_TOLERANCE
            )
            .unwrap()
        );
    }

    #[test]
    fn different_values_are_not_equal() {
        assert!(
            !approximately_equal(
                1.0,
                1.1,
                DEFAULT_TOLERANCE
            )
            .unwrap()
        );
    }

    #[test]
    fn nan_is_rejected() {
        assert!(ensure_finite(f64::NAN, "test").is_err());
    }

    #[test]
    fn negative_tolerance_is_rejected() {
        assert!(validate_tolerance(-0.1).is_err());
    }

    #[test]
    fn absolute_difference_is_calculated() {
        assert_eq!(
            absolute_difference(8.0, 3.0).unwrap(),
            5.0
        );
    }
}
