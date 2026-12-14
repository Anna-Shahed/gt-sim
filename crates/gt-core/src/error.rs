
use thiserror::Error;

/// Errors produced by mathematical operations in gt-core.
#[derive(Debug, Error, PartialEq)]
pub enum MathError {
    /// A mathematical structure was created with a zero dimension.
    #[error("dimension must be greater than zero")]
    ZeroDimension,

    /// The supplied data does not match the declared dimensions.
    #[error(
        "invalid data length: expected {expected} elements, received {actual}"
    )]
    InvalidDataLength {
        /// Expected number of elements.
        expected: usize,

        /// Actual number of elements.
        actual: usize,
    },

    /// The requested dimensions overflowed the platform's address space.
    #[error("dimension multiplication overflow")]
    DimensionOverflow,

    /// A numerical value was not finite.
    #[error("{context} must be finite, received {value}")]
    NonFiniteValue {
        /// Description of the value being validated.
        context: &'static str,

        /// Invalid numerical value.
        value: f64,
    },

    /// A vector or matrix operation received incompatible dimensions.
    #[error(
        "dimension mismatch: expected {expected}, received {actual}"
    )]
    DimensionMismatch {
        /// Expected dimension.
        expected: usize,

        /// Actual dimension.
        actual: usize,
    },

    /// Matrix multiplication received incompatible shapes.
    #[error(
        "cannot multiply matrices with shapes ({left_rows}, {left_cols}) \
         and ({right_rows}, {right_cols})"
    )]
    MatrixMultiplicationMismatch {
        /// Number of rows in the left matrix.
        left_rows: usize,

        /// Number of columns in the left matrix.
        left_cols: usize,

        /// Number of rows in the right matrix.
        right_rows: usize,

        /// Number of columns in the right matrix.
        right_cols: usize,
    },

    /// A requested matrix element was outside its dimensions.
    #[error(
        "matrix index out of bounds: row {row}, column {column}"
    )]
    MatrixIndexOutOfBounds {
        /// Requested row.
        row: usize,

        /// Requested column.
        column: usize,
    },

    /// A requested vector element was outside its dimensions.
    #[error("vector index out of bounds: index {index}")]
    VectorIndexOutOfBounds {
        /// Requested index.
        index: usize,
    },

    /// A matrix operation requires a square matrix.
    #[error("operation requires a square matrix")]
    MatrixNotSquare,

    /// A matrix supplied through rows was not rectangular.
    #[error("matrix rows must all have the same length")]
    NonRectangularMatrix,

    /// A normalization operation received a zero vector.
    #[error("cannot normalize a zero vector")]
    CannotNormalizeZeroVector,

    /// A probability was negative.
    #[error(
        "probability at index {index} cannot be negative: {value}"
    )]
    NegativeProbability {
        /// Index of the invalid probability.
        index: usize,

        /// Invalid probability.
        value: f64,
    },

    /// A probability exceeded one.
    #[error(
        "probability at index {index} exceeds one: {value}"
    )]
    ProbabilityAboveOne {
        /// Index of the invalid probability.
        index: usize,

        /// Invalid probability.
        value: f64,
    },

    /// Probabilities did not sum to one within the accepted tolerance.
    #[error(
        "probabilities must sum to one; received {sum}, tolerance {tolerance}"
    )]
    ProbabilitySumMismatch {
        /// Actual probability sum.
        sum: f64,

        /// Accepted absolute tolerance.
        tolerance: f64,
    },

    /// A probability distribution cannot be empty.
    #[error("probability distribution cannot be empty")]
    EmptyProbabilityDistribution,

    /// Probability weights cannot all be zero.
    #[error("probability weights must have a positive sum")]
    ZeroProbabilityWeightSum,

    /// A numerical tolerance was invalid.
    #[error("tolerance must be finite and non-negative")]
    InvalidTolerance,

    /// A probability or vector index was outside the available range.
    #[error("index out of bounds: index {index}, length {length}")]
    IndexOutOfBounds {
        /// Requested index.
        index: usize,

        /// Available number of elements.
        length: usize,
    },
}
