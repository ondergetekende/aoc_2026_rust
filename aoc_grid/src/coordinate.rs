//! A simple 2D coordinate type.
//!
//! This module provides a simple 2D coordinate type that can be used to represent points on a
//! grid. It is intended to be used in conjunction with the `Grid` type, which provides a 2D grid
//! data structure.

use std::fmt::Debug;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::grid_index::GridIndex;

#[derive(Clone, Copy, Eq, Hash)]
pub struct Coordinate {
    pub x: isize,
    pub y: isize,
}

impl Coordinate {
    #[must_use]
    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub const fn manhattan_distance(self, other: Self) -> usize {
        ((self.x - other.x).abs() + (self.y - other.y).abs()) as usize
    }

    // Rotate counter-clockwise 90 degrees around origin
    //
    pub const fn rotate_ccw(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
    /// Rotate clockwise 90 degrees around origin
    pub const fn rotate_cw(self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    /// Rotate `times` * 90 degrees CW around origin
    pub fn rotate(&self, times: isize) -> Self {
        match times.rem_euclid(4) {
            0 => *self,
            1 => self.rotate_cw(),
            2 => Self {
                x: -self.x,
                y: -self.y,
            },
            3 => self.rotate_ccw(),
            _ => unreachable!(),
        }
    }
    /// Flip over X axis
    pub const fn flip_x(self) -> Self {
        Self {
            x: self.x,
            y: -self.y,
        }
    }

    /// Flip over Y axis
    pub const fn flip_y(self) -> Self {
        Self {
            x: -self.x,
            y: self.y,
        }
    }
}

impl Debug for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T> From<(T, T)> for Coordinate
where
    (T, T): GridIndex,
{
    fn from(value: (T, T)) -> Self {
        Self {
            x: value.x(),
            y: value.y(),
        }
    }
}

impl<T> PartialEq<T> for Coordinate
where
    T: GridIndex,
{
    fn eq(&self, other: &T) -> bool {
        if !other.is_representable_by_isize() {
            return false;
        }
        self.x == other.x() && self.y == other.y()
    }
}

impl<T> PartialEq<Coordinate> for (T, T)
where
    (T, T): GridIndex,
{
    fn eq(&self, other: &Coordinate) -> bool {
        other.eq(self)
    }
}

// =================================================================================================
// Adding

impl<T> Add<T> for Coordinate
where
    T: GridIndex,
{
    type Output = Self;

    fn add(self, other: T) -> Self::Output {
        Self {
            x: self.x + other.x(),
            y: self.y + other.y(),
        }
    }
}

impl<T> AddAssign<T> for Coordinate
where
    T: GridIndex,
{
    fn add_assign(&mut self, other: T) {
        self.x += other.x();
        self.y += other.y();
    }
}

// =================================================================================================
// Subtraction

impl<T> Sub<T> for Coordinate
where
    T: GridIndex,
{
    type Output = Self;

    fn sub(self, other: T) -> Self::Output {
        Self {
            x: self.x - other.x(),
            y: self.y - other.y(),
        }
    }
}

impl<T> SubAssign<T> for Coordinate
where
    T: GridIndex,
{
    fn sub_assign(&mut self, other: T) {
        self.x -= other.x();
        self.y -= other.y();
    }
}

// =================================================================================================
// Multiplication

macro_rules! implement_mul {
    ($t: ty) => {
        impl Mul<$t> for Coordinate {
            type Output = Self;

            fn mul(self, other: $t) -> Self::Output {
                Self {
                    x: self.x * other as isize,
                    y: self.y * other as isize,
                }
            }
        }

        impl Mul<Coordinate> for $t {
            type Output = Coordinate;

            fn mul(self, other: Coordinate) -> Self::Output {
                Coordinate::new(self as isize * other.x, self as isize * other.y)
            }
        }

        impl MulAssign<$t> for Coordinate {
            fn mul_assign(&mut self, other: $t) {
                self.x *= other as isize;
                self.y *= other as isize;
            }
        }
    };
}
implement_mul!(isize);
implement_mul!(i8);
implement_mul!(i16);
implement_mul!(i32);
implement_mul!(i64);
implement_mul!(i128);
implement_mul!(usize);
implement_mul!(u8);
implement_mul!(u16);
implement_mul!(u32);
implement_mul!(u64);
implement_mul!(u128);

// =================================================================================================
// Negation

impl Neg for Coordinate {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        let mut coord = Coordinate::new(1, 2);
        coord += (3, 4);
        assert_eq!(coord, (4, 6));
        assert_eq!(Coordinate::new(1, 2) + (3, 4), (4, 6));

        assert_eq!((4, 6), Coordinate::new(1, 2) + (3, 4));
    }

    #[test]
    fn test_subtraction() {
        let mut coord = Coordinate::new(4, 6);
        coord -= (3, 4);
        assert_eq!(coord, (1, 2));
        assert_eq!(Coordinate::new(4, 6) - (3, 4), (1, 2));
    }

    #[test]
    fn test_negation() {
        let coord = Coordinate::new(3, -4);
        let neg_coord = -coord;
        assert_eq!(neg_coord, (-3, 4));
    }

    #[test]
    fn test_multiplication() {
        let mut coord = Coordinate::new(2, 3);
        coord *= 4;
        assert_eq!(coord, (8, 12));
        assert_eq!(Coordinate::new(2, 3) * 4, (8, 12));
        assert_eq!(4 * Coordinate::new(2, 3), (8, 12));
    }

    #[test]
    fn test_conversion() {
        assert_eq!(Coordinate::from((3, 4)), Coordinate::new(3, 4));

        let c: Coordinate = (3, 4).into();
        assert_eq!(c, Coordinate::new(3, 4));
    }

    #[test]
    fn test_rotate() {
        let c = Coordinate::new(1, 2);
        assert_eq!(c.rotate(-1), Coordinate::new(-2, 1));
        assert_eq!(c.rotate(0), Coordinate::new(1, 2));
        assert_eq!(c.rotate(1), Coordinate::new(2, -1));
        assert_eq!(c.rotate(2), Coordinate::new(-1, -2));
        assert_eq!(c.rotate(3), Coordinate::new(-2, 1));
        assert_eq!(c.rotate(4), Coordinate::new(1, 2));
    }

    #[test]
    fn test_flip() {
        let c = Coordinate::new(1, 2);
        assert_eq!(c.flip_x(), Coordinate::new(1, -2));
        assert_eq!(c.flip_y(), Coordinate::new(-1, 2));
        assert_eq!(c.flip_x().flip_y(), c.rotate(2));
    }
}
