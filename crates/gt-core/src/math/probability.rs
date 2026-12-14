
use serde::{Deserialize, Serialize};

use crate::error::MathError;
use crate::math::scalar::{
    ensure_finite,
    DEFAULT_TOLERANCE,
};

/// A finite probability distribution.
///
/// Every probability must be non-negative and the probabilities
/// must sum to one within the specified numerical tolerance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbabilityDistribution {
    probabilities: Vec<f64>,
}

impl ProbabilityDistribution {
    /// Creates a probability distribution using the default tolerance.
    pub fn new(probabilities: Vec<f64>) -> Result<Self, MathError> {
        Self::with_tolerance(probabilities, DEFAULT_TOLERANCE)
    }

    /// Creates a distribution with a custom sum tolerance.
    pub fn with_tolerance(
        probabilities: Vec<f64>,
        tolerance: f64,
    ) -> Result<Self, MathError> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return Err(MathError::InvalidTolerance);
        }

        if probabilities.is_empty() {
            return Err(MathError::EmptyProbabilityDistribution);
        }

        for (index, probability) in probabilities.iter().enumerate() {
            ensure_finite(*probability, "probability")?;

            if *probability < 0.0 {
                return Err(MathError::NegativeProbability {
                    index,
                    value: *probability,
                });
            }

            if *probability > 1.0 {
                return Err(MathError::ProbabilityAboveOne {
                    index,
                    value: *probability,
                });
            }
        }

        let sum: f64 = probabilities.iter().sum();

        if !sum.is_finite() {
            return Err(MathError::NonFiniteValue {
                context: "probability sum",
                value: sum,
            });
        }

        if (sum - 1.0).abs() > tolerance {
            return Err(MathError::ProbabilitySumMismatch {
                sum,
                tolerance,
            });
        }

        Ok(Self { probabilities })
    }

    /// Creates a uniform distribution over a given number of outcomes.
    pub fn uniform(outcomes: usize) -> Result<Self, MathError> {
        if outcomes == 0 {
            return Err(MathError::ZeroDimension);
        }

        let probability = 1.0 / outcomes as f64;

        Self::new(vec![probability; outcomes])
    }

    /// Converts non-negative weights into a normalized distribution.
    ///
    /// Unlike `new`, the input values do not need to sum to one.
    pub fn from_weights(
        weights: Vec<f64>,
    ) -> Result<Self, MathError> {
        if weights.is_empty() {
            return Err(MathError::EmptyProbabilityDistribution);
        }

        for (index, weight) in weights.iter().enumerate() {
            ensure_finite(*weight, "probability weight")?;

            if *weight < 0.0 {
                return Err(MathError::NegativeProbability {
                    index,
                    value: *weight,
                });
            }
        }

        let sum: f64 = weights.iter().sum();

        if !sum.is_finite() {
            return Err(MathError::NonFiniteValue {
                context: "probability weight sum",
                value: sum,
            });
        }

        if sum <= 0.0 {
            return Err(MathError::ZeroProbabilityWeightSum);
        }

        let probabilities = weights
            .into_iter()
            .map(|weight| weight / sum)
            .collect();

        Self::new(probabilities)
    }

    /// Returns the number of outcomes.
    pub fn outcomes(&self) -> usize {
        self.probabilities.len()
    }

    /// Returns the probabilities as an immutable slice.
    pub fn as_slice(&self) -> &[f64] {
        &self.probabilities
    }

    /// Returns the probability assigned to an outcome.
    pub fn probability(
        &self,
        index: usize,
    ) -> Result<f64, MathError> {
        self.probabilities
            .get(index)
            .copied()
            .ok_or(MathError::IndexOutOfBounds {
                index,
                length: self.outcomes(),
            })
    }

    /// Returns the sum of all probabilities.
    pub fn sum(&self) -> f64 {
        self.probabilities.iter().sum()
    }

    /// Returns the number of outcomes with strictly positive probability.
    pub fn support_size(&self) -> usize {
        self.probabilities
            .iter()
            .filter(|probability| **probability > 0.0)
            .count()
    }

    /// Calculates Shannon entropy using the natural logarithm.
    ///
    /// Entropy is measured in nats.
    ///
    /// H(P) = -sum(p_i * ln(p_i))
    pub fn entropy(&self) -> f64 {
        -self
            .probabilities
            .iter()
            .filter(|probability| **probability > 0.0)
            .map(|probability| probability * probability.ln())
            .sum::<f64>()
    }

    /// Calculates the expected value of an outcome-value vector.
    ///
    /// The values must have the same dimension as the distribution.
    pub fn expected_value(
        &self,
        outcome_values: &[f64],
    ) -> Result<f64, MathError> {
        if self.outcomes() != outcome_values.len() {
            return Err(MathError::DimensionMismatch {
                expected: self.outcomes(),
                actual: outcome_values.len(),
            });
        }

        let mut expected_value = 0.0;

        for (index, value) in outcome_values.iter().enumerate() {
            ensure_finite(*value, "outcome value")?;

            expected_value += self.probabilities[index] * value;
        }

        ensure_finite(expected_value, "expected value")?;

        Ok(expected_value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_distribution_can_be_created() {
        let distribution =
            ProbabilityDistribution::new(vec![0.25, 0.75]).unwrap();

        assert_eq!(distribution.outcomes(), 2);
        assert_eq!(distribution.sum(), 1.0);
    }

    #[test]
    fn uniform_distribution_is_correct() {
        let distribution =
            ProbabilityDistribution::uniform(4).unwrap();

        for probability in distribution.as_slice() {
            assert!((*probability - 0.25).abs() < 1e-9);
        }
    }

    #[test]
    fn weights_are_normalized() {
        let distribution =
            ProbabilityDistribution::from_weights(vec![2.0, 3.0, 5.0])
                .unwrap();

        assert_eq!(distribution.as_slice(), &[0.2, 0.3, 0.5]);
    }

    #[test]
    fn negative_probability_is_rejected() {
        let result =
            ProbabilityDistribution::new(vec![1.2, -0.2]);

        assert!(result.is_err());
    }

    #[test]
    fn incorrect_probability_sum_is_rejected() {
        let result =
            ProbabilityDistribution::new(vec![0.2, 0.2]);

        assert!(result.is_err());
    }

    #[test]
    fn empty_distribution_is_rejected() {
        assert!(ProbabilityDistribution::new(vec![]).is_err());
    }

    #[test]
    fn zero_weight_sum_is_rejected() {
        let result =
            ProbabilityDistribution::from_weights(vec![0.0, 0.0]);

        assert!(result.is_err());
    }

    #[test]
    fn entropy_of_uniform_binary_distribution_is_correct() {
        let distribution =
            ProbabilityDistribution::uniform(2).unwrap();

        let expected = 2.0_f64.ln();

        assert!((distribution.entropy() - expected).abs() < 1e-9);
    }

    #[test]
    fn expected_value_is_correct() {
        let distribution =
            ProbabilityDistribution::new(vec![0.25, 0.75]).unwrap();

        let expected =
            distribution.expected_value(&[10.0, 20.0]).unwrap();

        assert_eq!(expected, 17.5);
    }

    #[test]
    fn expected_value_requires_matching_dimensions() {
        let distribution =
            ProbabilityDistribution::uniform(2).unwrap();

        assert!(
            distribution.expected_value(&[10.0, 20.0, 30.0]).is_err()
        );
    }

    #[test]
    fn zero_probability_does_not_affect_entropy() {
        let distribution =
            ProbabilityDistribution::new(vec![1.0, 0.0]).unwrap();

        assert_eq!(distribution.entropy(), 0.0);
    }
}
