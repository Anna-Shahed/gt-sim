
use serde::{Deserialize, Serialize};

use crate::error::MathError;
use crate::math::scalar::ensure_finite;

/// A dense one-dimensional numerical vector.
///
/// The vector stores finite f64 values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vector {
    values: Vec<f64>,
}

impl Vector {
    /// Creates a vector from numerical values.
    pub fn new(values: Vec<f64>) -> Result<Self, MathError> {
        if values.is_empty() {
            return Err(MathError::ZeroDimension);
        }

        for value in &values {
            ensure_finite(*value, "vector element")?;
        }

        Ok(Self { values })
    }

    /// Creates a zero vector of the requested dimension.
    pub fn zeros(dimension: usize) -> Result<Self, MathError> {
        if dimension == 0 {
            return Err(MathError::ZeroDimension);
        }

        Ok(Self {
            values: vec![0.0; dimension],
        })
    }

    /// Creates a vector containing the same value in every position.
    pub fn filled(
        dimension: usize,
        value: f64,
    ) -> Result<Self, MathError> {
        if dimension == 0 {
            return Err(MathError::ZeroDimension);
        }

        ensure_finite(value, "filled vector value")?;

        Ok(Self {
            values: vec![value; dimension],
        })
    }

    /// Returns the number of elements in the vector.
    pub fn dimension(&self) -> usize {
        self.values.len()
    }

    /// Returns true if the vector contains no elements.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns an immutable slice of the vector values.
    pub fn as_slice(&self) -> &[f64] {
        &self.values
    }

    /// Returns an element at the specified index.
    pub fn get(&self, index: usize) -> Result<f64, MathError> {
        self.values
            .get(index)
            .copied()
            .ok_or(MathError::VectorIndexOutOfBounds { index })
    }

    /// Returns the sum of all vector elements.
    pub fn sum(&self) -> f64 {
        self.values.iter().sum()
    }

    /// Returns the dot product of two vectors.
    pub fn dot(&self, other: &Self) -> Result<f64, MathError> {
        self.ensure_same_dimension(other)?;

        Ok(self
            .values
            .iter()
            .zip(other.values.iter())
            .map(|(left, right)| left * right)
            .sum())
    }

    /// Returns the Euclidean norm of the vector.
    pub fn norm(&self) -> f64 {
        self.values
            .iter()
            .map(|value| value * value)
            .sum::<f64>()
            .sqrt()
    }

    /// Returns a vector with the same direction and unit length.
    pub fn normalized(&self) -> Result<Self, MathError> {
        let norm = self.norm();

        if norm == 0.0 {
            return Err(MathError::CannotNormalizeZeroVector);
        }

        Self::new(
            self.values
                .iter()
                .map(|value| value / norm)
                .collect(),
        )
    }

    /// Adds two vectors element by element.
    pub fn add(&self, other: &Self) -> Result<Self, MathError> {
        self.ensure_same_dimension(other)?;

        Self::new(
            self.values
                .iter()
                .zip(other.values.iter())
                .map(|(left, right)| left + right)
                .collect(),
        )
    }

    /// Subtracts another vector element by element.
    pub fn subtract(&self, other: &Self) -> Result<Self, MathError> {
        self.ensure_same_dimension(other)?;

        Self::new(
            self.values
                .iter()
                .zip(other.values.iter())
                .map(|(left, right)| left - right)
                .collect(),
        )
    }

    /// Multiplies every element by a scalar.
    pub fn scale(&self, scalar: f64) -> Result<Self, MathError> {
        ensure_finite(scalar, "vector scale")?;

        Self::new(
            self.values
                .iter()
                .map(|value| value * scalar)
                .collect(),
        )
    }

    fn ensure_same_dimension(
        &self,
        other: &Self,
    ) -> Result<(), MathError> {
        if self.dimension() != other.dimension() {
            return Err(MathError::DimensionMismatch {
                expected: self.dimension(),
                actual: other.dimension(),
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_creation_works() {
        let vector = Vector::new(vec![1.0, 2.0, 3.0]).unwrap();

        assert_eq!(vector.dimension(), 3);
        assert_eq!(vector.as_slice(), &[1.0, 2.0, 3.0]);
    }

    #[test]
    fn zero_dimension_is_rejected() {
        assert!(Vector::new(vec![]).is_err());
    }

    #[test]
    fn dot_product_is_correct() {
        let first = Vector::new(vec![1.0, 2.0, 3.0]).unwrap();
        let second = Vector::new(vec![4.0, 5.0, 6.0]).unwrap();

        assert_eq!(first.dot(&second).unwrap(), 32.0);
    }

    #[test]
    fn vector_addition_is_correct() {
        let first = Vector::new(vec![1.0, 2.0]).unwrap();
        let second = Vector::new(vec![3.0, 4.0]).unwrap();

        let result = first.add(&second).unwrap();

        assert_eq!(result.as_slice(), &[4.0, 6.0]);
    }

    #[test]
    fn vector_subtraction_is_correct() {
        let first = Vector::new(vec![5.0, 7.0]).unwrap();
        let second = Vector::new(vec![2.0, 3.0]).unwrap();

        let result = first.subtract(&second).unwrap();

        assert_eq!(result.as_slice(), &[3.0, 4.0]);
    }

    #[test]
    fn vector_scaling_is_correct() {
        let vector = Vector::new(vec![1.0, 2.0]).unwrap();

        let result = vector.scale(3.0).unwrap();

        assert_eq!(result.as_slice(), &[3.0, 6.0]);
    }

    #[test]
    fn vector_normalization_is_correct() {
        let vector = Vector::new(vec![3.0, 4.0]).unwrap();

        let result = vector.normalized().unwrap();

        assert!((result.get(0).unwrap() - 0.6).abs() < 1e-9);
        assert!((result.get(1).unwrap() - 0.8).abs() < 1e-9);
    }

    #[test]
    fn zero_vector_cannot_be_normalized() {
        let vector = Vector::zeros(3).unwrap();

        assert!(vector.normalized().is_err());
    }

    #[test]
    fn incompatible_dimensions_are_rejected() {
        let first = Vector::new(vec![1.0, 2.0]).unwrap();
        let second = Vector::new(vec![1.0, 2.0, 3.0]).unwrap();

        assert!(first.dot(&second).is_err());
    }
}
