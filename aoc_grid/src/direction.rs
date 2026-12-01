use crate::coordinate::Coordinate;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// A direction on a grid.
///
/// The variants are declared in clockwise order, starting at Up. The discriminant of a variant is
/// therefore equal to its index in [`Direction::CARDINAL_8`], and the rotation helpers rely on that
/// invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    UpRight,
    Right,
    DownRight,
    Down,
    DownLeft,
    Left,
    UpLeft,
}

impl Direction {
    // The four cardinal directions, not including diagonals.
    pub const CARDINAL_4: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    // The eight cardinal directions, including diagonals, in clockwise order.
    pub const CARDINAL_8: [Self; 8] = [
        Self::Up,
        Self::UpRight,
        Self::Right,
        Self::DownRight,
        Self::Down,
        Self::DownLeft,
        Self::Left,
        Self::UpLeft,
    ];

    /// Rotates by `steps` quarter turns (90 degrees) clockwise. Diagonal directions rotate by 90
    /// degrees as well, so they move to the next diagonal.
    #[must_use]
    pub const fn rotate_clockwise_4(self, steps: isize) -> Self {
        Self::CARDINAL_8[(self as isize + steps * 2).rem_euclid(8) as usize]
    }

    /// Rotates by `steps` eighth turns (45 degrees) clockwise.
    #[must_use]
    pub const fn rotate_clockwise_8(self, steps: isize) -> Self {
        Self::CARDINAL_8[(self as isize + steps).rem_euclid(8) as usize]
    }

    #[must_use]
    pub const fn clockwise_4(self) -> Self {
        self.rotate_clockwise_4(1)
    }

    #[must_use]
    pub const fn counter_clockwise_4(self) -> Self {
        self.rotate_clockwise_4(-1)
    }

    #[must_use]
    pub const fn clockwise_8(self) -> Self {
        self.rotate_clockwise_8(1)
    }

    #[must_use]
    pub const fn counter_clockwise_8(self) -> Self {
        self.rotate_clockwise_8(-1)
    }

    #[must_use]
    pub const fn opposite(self) -> Self {
        self.rotate_clockwise_4(2)
    }
}

macro_rules! implement_conversion {
    ( $t:ty ) => {
        impl From<$t> for Direction {
            /// Converts a direction index to a direction, wrapping out-of-range values.
            fn from(value: $t) -> Self {
                Self::CARDINAL_8[value.rem_euclid(8) as usize]
            }
        }
    };
}
implement_conversion!(isize);
implement_conversion!(i8);
implement_conversion!(i16);
implement_conversion!(i32);
implement_conversion!(i64);
implement_conversion!(i128);
implement_conversion!(usize);
implement_conversion!(u8);
implement_conversion!(u16);
implement_conversion!(u32);
implement_conversion!(u64);
implement_conversion!(u128);

impl From<Direction> for Coordinate {
    fn from(dir: Direction) -> Self {
        Coordinate::from(&dir)
    }
}

impl From<&Direction> for Coordinate {
    fn from(dir: &Direction) -> Self {
        match dir {
            Direction::Up => Coordinate::new(0, -1),
            Direction::Down => Coordinate::new(0, 1),
            Direction::Left => Coordinate::new(-1, 0),
            Direction::Right => Coordinate::new(1, 0),

            Direction::UpRight => Coordinate::new(1, -1),
            Direction::UpLeft => Coordinate::new(-1, -1),
            Direction::DownRight => Coordinate::new(1, 1),
            Direction::DownLeft => Coordinate::new(-1, 1),
        }
    }
}

impl Add<Direction> for Coordinate {
    type Output = Coordinate;

    fn add(self, rhs: Direction) -> Self::Output {
        let rhs: Coordinate = (&rhs).into();
        Coordinate::new(self.x + rhs.x, self.y + rhs.y)
    }
}
impl Add<Coordinate> for Direction {
    type Output = Coordinate;

    fn add(self, rhs: Coordinate) -> Self::Output {
        let lhs: Coordinate = (&self).into();
        Coordinate::new(lhs.x + rhs.x, lhs.y + rhs.y)
    }
}

impl AddAssign<Direction> for Coordinate {
    fn add_assign(&mut self, rhs: Direction) {
        let rhs: Coordinate = (&rhs).into();
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub<Coordinate> for Direction {
    type Output = Coordinate;

    fn sub(self, rhs: Coordinate) -> Self::Output {
        let lhs: Coordinate = (&self).into();
        Coordinate::new(lhs.x - rhs.x, lhs.y - rhs.y)
    }
}

impl Sub<Direction> for Coordinate {
    type Output = Coordinate;

    fn sub(self, rhs: Direction) -> Self::Output {
        let rhs: Coordinate = (&rhs).into();
        Coordinate::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign<Direction> for Coordinate {
    fn sub_assign(&mut self, rhs: Direction) {
        let rhs: Coordinate = (&rhs).into();
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        self.opposite()
    }
}

impl Mul<isize> for Direction {
    type Output = Coordinate;

    fn mul(self, rhs: isize) -> Self::Output {
        let lhs: Coordinate = (self).into();
        Coordinate::new(lhs.x * rhs, lhs.y * rhs)
    }
}

impl From<Direction> for char {
    fn from(value: Direction) -> char {
        match value {
            Direction::Up => '🡑',
            Direction::Down => '🡓',
            Direction::Left => '🡐',
            Direction::Right => '🡒',

            Direction::UpRight => '↗',
            Direction::UpLeft => '↖',
            Direction::DownRight => '↘',
            Direction::DownLeft => '↙',
        }
    }
}

impl TryFrom<char> for Direction {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '🡑' => Ok(Direction::Up),
            '🡓' => Ok(Direction::Down),
            '🡐' => Ok(Direction::Left),
            '🡒' => Ok(Direction::Right),
            '↗' => Ok(Direction::UpRight),
            '↖' => Ok(Direction::UpLeft),
            '↘' => Ok(Direction::DownRight),
            '↙' => Ok(Direction::DownLeft),

            'v' => Ok(Direction::Down),
            '^' => Ok(Direction::Up),
            '<' => Ok(Direction::Left),
            '>' => Ok(Direction::Right),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direction_cast() {
        assert_eq!(Coordinate::new(0, -1), Coordinate::from(Direction::Up));
        assert_eq!(Coordinate::new(0, 1), Coordinate::from(Direction::Down));
        assert_eq!(Coordinate::new(-1, 0), Coordinate::from(Direction::Left));
        assert_eq!(Coordinate::new(1, 0), Coordinate::from(Direction::Right));

        assert_eq!(Coordinate::new(1, -1), Coordinate::from(Direction::UpRight));
        assert_eq!(Coordinate::new(-1, -1), Coordinate::from(Direction::UpLeft));
        assert_eq!(
            Coordinate::new(1, 1),
            Coordinate::from(Direction::DownRight)
        );
        assert_eq!(
            Coordinate::new(-1, 1),
            Coordinate::from(Direction::DownLeft)
        );
    }

    /// The rotation helpers index CARDINAL_8 by discriminant, so declaration order must match it.
    #[test]
    fn test_discriminant_matches_cardinal_order() {
        for (index, direction) in Direction::CARDINAL_8.iter().enumerate() {
            assert_eq!(*direction as usize, index);
        }
    }

    #[test]
    fn test_rotation() {
        assert_eq!(Direction::Up, Direction::Left.clockwise_4());
        assert_eq!(Direction::UpLeft, Direction::Left.clockwise_8());

        assert_eq!(Direction::Up, Direction::Up.rotate_clockwise_4(0));
        assert_eq!(Direction::Right, Direction::Up.rotate_clockwise_4(1));
        assert_eq!(Direction::Left, Direction::Up.rotate_clockwise_8(-2));
        assert_eq!(Direction::Down, Direction::Up.opposite());
        assert_eq!(
            Direction::Up,
            Direction::Up.counter_clockwise_4().clockwise_4()
        );

        assert_eq!(Direction::UpLeft.rotate_clockwise_4(0), Direction::UpLeft);
    }

    #[test]
    fn test_from_index_wraps() {
        assert_eq!(Direction::Up, Direction::from(0isize));
        assert_eq!(Direction::UpLeft, Direction::from(7isize));
        assert_eq!(Direction::Up, Direction::from(8isize));
        assert_eq!(Direction::UpLeft, Direction::from(-1isize));
        assert_eq!(Direction::Up, Direction::from(0usize));
        assert_eq!(Direction::UpLeft, Direction::from(7usize));
        assert_eq!(Direction::Up, Direction::from(8usize));
    }

    #[test]
    fn test_math() {
        assert_eq!(Coordinate::new(1, 2) + Direction::Up, Coordinate::new(1, 1));
        assert_eq!(Direction::Up + Coordinate::new(1, 2), Coordinate::new(1, 1));
        let mut coord = Coordinate::new(1, 2);
        coord += Direction::Up;
        assert_eq!(coord, Coordinate::new(1, 1));
    }

    #[test]
    fn test_conversion() {
        assert_eq!(Coordinate::from(Direction::Up), Coordinate::new(0, -1));
        assert_eq!(Coordinate::from(Direction::Down), Coordinate::new(0, 1));
        assert_eq!(Coordinate::from(Direction::Left), Coordinate::new(-1, 0));
        assert_eq!(Coordinate::from(Direction::Right), Coordinate::new(1, 0));

        assert_eq!(Coordinate::from(Direction::UpRight), Coordinate::new(1, -1));
        assert_eq!(Coordinate::from(Direction::UpLeft), Coordinate::new(-1, -1));
        assert_eq!(
            Coordinate::from(Direction::DownRight),
            Coordinate::new(1, 1)
        );
        assert_eq!(
            Coordinate::from(Direction::DownLeft),
            Coordinate::new(-1, 1)
        );
    }
}
