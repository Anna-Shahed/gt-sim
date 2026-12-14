
use serde::{Deserialize, Serialize};

use crate::error::MathError;
use crate::math::scalar::ensure_finite;
use crate::math::vector::Vector;

/// A dense row-major numerical matrix.
///
/// Elements are stored in row-major order:
/// element (row, column) is stored at row * columns + column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Matrix {
    rows: usize,
    columns: usize,
    values: Vec<f64>,
}

impl Matrix {
    /// Creates a matrix from dimensions and row-major values.
    pub fn new(
        rows: usize,
        columns: usize,
        values: Vec<f64>,
    ) -> Result<Self, MathError> {
        if rows == 0 || columns == 0 {
            return Err(MathError::ZeroDimension);
        }

        let expected = rows
            .checked_mul(columns)
            .ok_or(MathError::DimensionOverflow)?;

        if values.len() != expected {
            return Err(MathError::InvalidDataLength {
                expected,
                actual: values.len(),
            });
        }

        for value in &values {
            ensure_finite(*value, "matrix element")?;
        }

        Ok(Self {
            rows,
            columns,
            values,
        })
    }

    /// Creates a matrix from a collection of rows.
    pub fn from_rows(
        rows: Vec<Vec<f64>>,
    ) -> Result<Self, MathError> {
        if rows.is_empty() || rows[0].is_empty() {
            return Err(MathError::ZeroDimension);
        }

        let row_count = rows.len();
        let column_count = rows[0].len();

        if rows.iter().any(|row| row.len() != column_count) {
            return Err(MathError::NonRectangularMatrix);
        }

        let values = rows.into_iter().flatten().collect();

        Self::new(row_count, column_count, values)
    }

    /// Creates a matrix filled with zeroes.
    pub fn zeros(
        rows: usize,
        columns: usize,
    ) -> Result<Self, MathError> {
        if rows == 0 || columns == 0 {
            return Err(MathError::ZeroDimension);
        }

        let length = rows
            .checked_mul(columns)
            .ok_or(MathError::DimensionOverflow)?;

        Ok(Self {
            rows,
            columns,
            values: vec![0.0; length],
        })
    }

    /// Creates an identity matrix.
    pub fn identity(dimension: usize) -> Result<Self, MathError> {
        if dimension == 0 {
            return Err(MathError::ZeroDimension);
        }

        let mut matrix = Self::zeros(dimension, dimension)?;

        for index in 0..dimension {
            matrix.values[index * dimension + index] = 1.0;
        }

        Ok(matrix)
    }

    /// Returns the number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the matrix dimensions.
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.columns)
    }

    /// Returns the total number of elements.
    pub fn element_count(&self) -> usize {
        self.values.len()
    }

    /// Returns the row-major underlying values.
    pub fn as_slice(&self) -> &[f64] {
        &self.values
    }

    /// Returns the element at a specified row and column.
    pub fn get(
        &self,
        row: usize,
        column: usize,
    ) -> Result<f64, MathError> {
        if row >= self.rows || column >= self.columns {
            return Err(MathError::MatrixIndexOutOfBounds {
                row,
                column,
            });
        }

        Ok(self.values[row * self.columns + column])
    }

    /// Returns a complete matrix row.
    pub fn row(&self, row: usize) -> Result<Vector, MathError> {
        if row >= self.rows {
            return Err(MathError::MatrixIndexOutOfBounds {
                row,
                column: 0,
            });
        }

        let start = row * self.columns;
        let end = start + self.columns;

        Vector::new(self.values[start..end].to_vec())
    }

    /// Returns a complete matrix column.
    pub fn column(
        &self,
        column: usize,
    ) -> Result<Vector, MathError> {
        if column >= self.columns {
            return Err(MathError::MatrixIndexOutOfBounds {
                row: 0,
                column,
            });
        }

        let values = (0..self.rows)
            .map(|row| self.values[row * self.columns + column])
            .collect();

        Vector::new(values)
    }

    /// Returns the transpose of the matrix.
    pub fn transpose(&self) -> Result<Self, MathError> {
        let mut values = Vec::with_capacity(self.values.len());

        for column in 0..self.columns {
            for row in 0..self.rows {
                values.push(
                    self.values[row * self.columns + column],
                );
            }
        }

        Self::new(self.columns, self.rows, values)
    }

    /// Adds another matrix element by element.
    pub fn add(&self, other: &Self) -> Result<Self, MathError> {
        self.ensure_same_shape(other)?;

        let values = self
            .values
            .iter()
            .zip(other.values.iter())
            .map(|(left, right)| left + right)
            .collect();

        Self::new(self.rows, self.columns, values)
    }

    /// Subtracts another matrix element by element.
    pub fn subtract(
        &self,
        other: &Self,
    ) -> Result<Self, MathError> {
        self.ensure_same_shape(other)?;

        let values = self
            .values
            .iter()
            .zip(other.values.iter())
            .map(|(left, right)| left - right)
            .collect();

        Self::new(self.rows, self.columns, values)
    }

    /// Multiplies every matrix element by a scalar.
    pub fn scale(&self, scalar: f64) -> Result<Self, MathError> {
        ensure_finite(scalar, "matrix scale")?;

        let values = self
            .values
            .iter()
            .map(|value| value * scalar)
            .collect();

        Self::new(self.rows, self.columns, values)
    }

    /// Multiplies this matrix by another matrix.
    ///
    /// If A has dimensions (m, n), B must have dimensions (n, p).
    /// The resulting matrix has dimensions (m, p).
    pub fn multiply(
        &self,
        other: &Self,
    ) -> Result<Self, MathError> {
        if self.columns != other.rows {
            return Err(MathError::MatrixMultiplicationMismatch {
                left_rows: self.rows,
                left_cols: self.columns,
                right_rows: other.rows,
                right_cols: other.columns,
            });
        }

        let mut result = vec![0.0; self.rows * other.columns];

        for row in 0..self.rows {
            for column in 0..other.columns {
                let mut sum = 0.0;

                for inner in 0..self.columns {
                    let left =
                        self.values[row * self.columns + inner];

                    let right =
                        other.values[inner * other.columns + column];

                    sum += left * right;
                }

                result[row * other.columns + column] = sum;
            }
        }

        Self::new(self.rows, other.columns, result)
    }

    /// Multiplies the matrix by a vector.
    ///
    /// The vector dimension must equal the number of matrix columns.
    pub fn multiply_vector(
        &self,
        vector: &Vector,
    ) -> Result<Vector, MathError> {
        if self.columns != vector.dimension() {
            return Err(MathError::DimensionMismatch {
                expected: self.columns,
                actual: vector.dimension(),
            });
        }

        let mut result = Vec::with_capacity(self.rows);

        for row in 0..self.rows {
            let mut sum = 0.0;

            for column in 0..self.columns {
                sum += self.values[row * self.columns + column]
                    * vector.as_slice()[column];
            }

            result.push(sum);
        }

        Vector::new(result)
    }

    fn ensure_same_shape(
        &self,
        other: &Self,
    ) -> Result<(), MathError> {
        if self.shape() != other.shape() {
            return Err(MathError::DimensionMismatch {
                expected: self.rows * self.columns,
                actual: other.rows * other.columns,
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_creation_works() {
        let matrix = Matrix::new(
            2,
            2,
            vec![1.0, 2.0, 3.0, 4.0],
        )
        .unwrap();

        assert_eq!(matrix.shape(), (2, 2));
        assert_eq!(matrix.element_count(), 4);
    }

    #[test]
    fn matrix_from_rows_works() {
        let matrix = Matrix::from_rows(vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
        ])
        .unwrap();

        assert_eq!(matrix.get(1, 0).unwrap(), 3.0);
    }

    #[test]
    fn non_rectangular_matrix_is_rejected() {
        let result = Matrix::from_rows(vec![
            vec![1.0, 2.0],
            vec![3.0],
        ]);

        assert!(result.is_err());
    }

    #[test]
    fn identity_matrix_is_correct() {
        let matrix = Matrix::identity(3).unwrap();

        assert_eq!(
            matrix.as_slice(),
            &[
                1.0, 0.0, 0.0,
                0.0, 1.0, 0.0,
                0.0, 0.0, 1.0,
            ]
        );
    }

    #[test]
    fn matrix_transpose_is_correct() {
        let matrix = Matrix::from_rows(vec![
            vec![1.0, 2.0, 3.0],
            vec![4.0, 5.0, 6.0],
        ])
        .unwrap();

        let transposed = matrix.transpose().unwrap();

        assert_eq!(transposed.shape(), (3, 2));

        assert_eq!(
            transposed.as_slice(),
            &[1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
        );
    }

    #[test]
    fn matrix_addition_is_correct() {
        let first = Matrix::from_rows(vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
        ])
        .unwrap();

        let second = Matrix::from_rows(vec![
            vec![5.0, 6.0],
            vec![7.0, 8.0],
        ])
        .unwrap();

        let result = first.add(&second).unwrap();

        assert_eq!(result.as_slice(), &[6.0, 8.0, 10.0, 12.0]);
    }

    #[test]
    fn matrix_multiplication_is_correct() {
        let first = Matrix::from_rows(vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
        ])
        .unwrap();

        let second = Matrix::from_rows(vec![
            vec![5.0, 6.0],
            vec![7.0, 8.0],
        ])
        .unwrap();

        let result = first.multiply(&second).unwrap();

        assert_eq!(result.as_slice(), &[19.0, 22.0, 43.0, 50.0]);
    }

    #[test]
    fn matrix_vector_multiplication_is_correct() {
        let matrix = Matrix::from_rows(vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
        ])
        .unwrap();

        let vector = Vector::new(vec![5.0, 6.0]).unwrap();

        let result = matrix.multiply_vector(&vector).unwrap();

        assert_eq!(result.as_slice(), &[17.0, 39.0]);
    }

    #[test]
    fn incompatible_matrix_dimensions_are_rejected() {
        let first = Matrix::zeros(2, 3).unwrap();
        let second = Matrix::zeros(2, 2).unwrap();

        assert!(first.multiply(&second).is_err());
    }

    #[test]
    fn matrix_out_of_bounds_is_rejected() {
        let matrix = Matrix::identity(2).unwrap();

        assert!(matrix.get(2, 0).is_err());
    }
}
