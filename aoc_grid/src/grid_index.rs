use crate::Coordinate;

/// A trait for types that can be used as indices in a grid.
/// This trait is used to abstract over different types that can represent grid coordinates, such as tuples or the Coordinate struct.
/// Uses x&y to represent column&row
/// Coordinated are signed and unbounded with respect to the grid dimensions. This is useful to allow
/// movement outside the grid, wrapping within the grid, or relative positioning.
pub trait GridIndex {
    /// Returns the x-coordinate of the index as an isize.
    /// Negative values are allowed and represent coordinates to the left of the origin.
    #[must_use]
    fn x(&self) -> isize;

    /// Returns the y-coordinate of the index as an isize.
    /// Negative values are allowed and represent coordinates above the origin.
    #[must_use]
    fn y(&self) -> isize;

    /// Returns true if the index can be represented by an isize.
    #[must_use]
    fn is_representable_by_isize(&self) -> bool;
}

#[macro_export]
macro_rules! implement_conversion {
    ( $t:ty ) => {
        impl GridIndex for ($t, $t) {
            fn x(&self) -> isize {
                self.0 as isize
            }

            fn y(&self) -> isize {
                self.1 as isize
            }

            fn is_representable_by_isize(&self) -> bool {
                <isize>::try_from(self.0).is_ok() && <isize>::try_from(self.1).is_ok()
            }
        }
        impl GridIndex for &($t, $t) {
            fn x(&self) -> isize {
                self.0 as isize
            }

            fn y(&self) -> isize {
                self.1 as isize
            }

            fn is_representable_by_isize(&self) -> bool {
                <isize>::try_from(self.0).is_ok() && <isize>::try_from(self.1).is_ok()
            }
        }
    };
}

implement_conversion!(isize);
implement_conversion!(usize);
implement_conversion!(i8);
implement_conversion!(u8);
implement_conversion!(i16);
implement_conversion!(u16);
implement_conversion!(i32);
implement_conversion!(u32);
implement_conversion!(i64);
implement_conversion!(u64);
implement_conversion!(i128);
implement_conversion!(u128);

impl GridIndex for Coordinate {
    fn x(&self) -> isize {
        self.0
    }

    fn y(&self) -> isize {
        self.1
    }

    fn is_representable_by_isize(&self) -> bool {
        true
    }
}

impl GridIndex for &Coordinate {
    fn x(&self) -> isize {
        self.0
    }

    fn y(&self) -> isize {
        self.1
    }

    fn is_representable_by_isize(&self) -> bool {
        true
    }
}
