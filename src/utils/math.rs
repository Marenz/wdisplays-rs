//! Mathematical utilities for wdisplays.
//!
//! This module provides mathematical helper functions used throughout the application.

use num_traits::{cast::AsPrimitive, sign::Signed};
use std::cmp::PartialOrd;

/// Returns the maximum of two values.
pub fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

/// Returns the minimum of two values.
pub fn min<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

/// Swaps two values.
pub fn swap<T: Copy>(a: T, b: T) -> (T, T) {
    (b, a)
}

/// Returns the absolute value of a number.
pub fn abs<T: Signed + PartialOrd>(a: T) -> T {
    if a >= T::zero() {
        a
    } else {
        -a
    }
}

/// Rounds a number to the nearest integer.
pub fn round<T: AsPrimitive<i32>>(a: T) -> i32 {
    a.as_()
}

/// Clamps a value between min and max.
pub fn clamp<T: PartialOrd + Copy>(value: T, min_val: T, max_val: T) -> T {
    if value < min_val {
        min_val
    } else if value > max_val {
        max_val
    } else {
        value
    }
}

/// Returns whether two floating point values are approximately equal.
pub fn approx_eq(a: f32, b: f32, epsilon: f32) -> bool {
    (a - b).abs() < epsilon
}

/// Returns whether two floating point values are approximately equal (with larger epsilon).
pub fn approx_eq_large(a: f32, b: f32, epsilon: f32) -> bool {
    (a - b).abs() < epsilon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max() {
        assert_eq!(max(3, 5), 5);
        assert_eq!(max(5, 3), 5);
        assert_eq!(max(3, 3), 3);
    }

    #[test]
    fn test_min() {
        assert_eq!(min(3, 5), 3);
        assert_eq!(min(5, 3), 3);
        assert_eq!(min(3, 3), 3);
    }

    #[test]
    fn test_swap() {
        let (a, b) = swap(3, 5);
        assert_eq!(a, 5);
        assert_eq!(b, 3);
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp(1, 0, 10), 1);
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(15, 0, 10), 10);
    }

    #[test]
    fn test_approx_eq() {
        assert!(approx_eq(1.0, 1.0, 0.0001));
        assert!(approx_eq(1.0, 1.00005, 0.0001));
        assert!(!approx_eq(1.0, 1.5, 0.0001));
    }
}
