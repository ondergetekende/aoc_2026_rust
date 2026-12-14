//! Grid module
//! A grid is a 2D array of cells, where each cell can be accessed by its x and y coordinates.

use std::{
    fmt::{self},
    ops::{Index, IndexMut},
    str::FromStr,
};

use crate::grid_index::GridIndex;
use crate::{Coordinate, grid::GridError::ParseError};

#[derive(PartialEq, Clone, Hash, Eq, Debug)]
pub enum GridError {
    DimensionMismatch {
        width1: usize,
        height1: usize,
        width2: usize,
        height2: usize,
    },
    JaggedDimensions {
        row: usize,
        expected: usize,
        actual: usize,
    },
    CapacityExceeded {
        width: usize,
        height: usize,
    },
    InsufficientCells {
        expected: usize,
        actual: usize,
    },
    ExcessCells {
        expected: usize,
        actual: usize,
    },
    ParseError,
}

/// A 2D grid of cells, indexed by x and y coordinates.
/// The origin (0, 0) is at the top-left corner of the grid, extending down and to the right.
#[derive(Clone, PartialEq, Hash, Eq)]
pub struct Grid<T> {
    /// The width of the grid (i.e. the number of columns).
    pub(crate) width: usize,
    /// The height of the grid (i.e. the number of rows).
    pub(crate) height: usize,
    /// The cells of the grid, stored in row-major order (i.e. entire rows are stored consecutively).
    pub(crate) cells: Vec<T>,
}

impl<T> Grid<T> {
    /// Creates a new Grid with the given width and height, with each cell initialized to the default value of T.
    /// Panics for grids with dimensions that would overflow isize.
    pub fn new(width: usize, height: usize) -> Self
    where
        T: Default + Clone,
    {
        Grid::new_with_default(width, height, T::default())
    }

    /// Creates a new Grid with the given width and height, with each cell initialized to the default value of T.
    /// Panics for grids with dimensions that would overflow isize.
    pub fn new_with_default(width: usize, height: usize, default: T) -> Self
    where
        T: Clone,
    {
        let w_isize = <isize>::try_from(width).expect("Grid width not representable by isize");
        let h_isize = <isize>::try_from(height).expect("Grid height not representable by isize");
        let capacity = w_isize
            .checked_mul(h_isize)
            .expect("Grid dimensions overflowed isize");

        let cells = vec![default; capacity as usize];
        Self {
            width,
            height,
            cells,
        }
    }

    /// Creates a new Grid with the given width and height, with each cell initialized to the given value.
    /// The provided iterator must yield exactly width * height elements, and be in row-major order (i.e. entire rows are provided consecutively).
    pub fn try_from_iter(
        width: usize,
        height: usize,
        cell_values: impl IntoIterator<Item = T>,
    ) -> Result<Self, GridError> {
        let w_isize = <isize>::try_from(width).expect("Grid width not representable by isize");
        let h_isize = <isize>::try_from(height).expect("Grid height not representable by isize");
        let capacity = w_isize
            .checked_mul(h_isize)
            .expect("Grid dimensions overflowed isize") as usize;

        let mut cells: Vec<T> = Vec::with_capacity(capacity);
        cells.extend(cell_values);

        if cells.len() < capacity {
            return Err(GridError::InsufficientCells {
                expected: capacity,
                actual: cells.len(),
            });
        }
        if cells.len() > capacity {
            return Err(GridError::ExcessCells {
                expected: capacity,
                actual: cells.len(),
            });
        }

        Ok(Self {
            width,
            height,
            cells,
        })
    }

    pub fn try_from_nested_iter(
        nested: impl IntoIterator<Item = impl IntoIterator<Item = T>>,
    ) -> Result<Self, GridError> {
        // Build an intermediate 2D vector from the nested iterator. Each row is collected into a Vec<T>.
        let v = nested
            .into_iter()
            .map(|row| row.into_iter().collect::<Vec<T>>())
            .collect::<Vec<Vec<T>>>();

        Grid::try_from(v)
    }

    /// Returns a new grid, with the cell contents rearranged such that rows become columns and columns become rows.
    pub fn transpose(self) -> Self {
        let width = self.width();
        let height = self.height();

        let mut cells = Vec::<T>::with_capacity(self.cells.len());

        // Make a vector of optional slots to hold the transposed cells. This allows us to move cells into their new positions without cloning.
        let mut slots: Vec<Option<T>> = self.cells.into_iter().map(Some).collect();

        for x in 0..width {
            for y in 0..height {
                cells.push(slots[y * width + x].take().unwrap());
            }
        }
        Self {
            width: height,
            height: width,
            cells,
        }
    }

    /// Returns the height of the grid (number of rows).
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the width of the grid (number of columns).
    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Wraps a coordinate to be inside the grid boundaries.
    /// This simulates a toroidal grid, where coordinates wrap around at the edges.
    /// This requires a coordinate representable by an isize, panics otherwise.
    /// Zero-sized grids are considered empty and cannot have coordinates wrapped.
    pub fn wrap<U: GridIndex>(&self, pos: U) -> Coordinate {
        if !pos.is_representable_by_isize() {
            panic!("Coordinate not representable by an isize");
        }
        if self.width() == 0 || self.height() == 0 {
            panic!("Cannot wrap coordinates in an empty grid");
        }

        let w = self.width() as isize;
        let h = self.height() as isize;

        let x = pos.x().rem_euclid(w);
        let y = pos.y().rem_euclid(h);
        Coordinate::new(x, y)
    }

    /// Linearizes a 2D coordinate into a 1D index, to use for the underlying array.
    /// Coordinates outside the grid boundaries will return None.
    fn offset<U: GridIndex>(&self, pos: U) -> Option<usize> {
        if !pos.is_representable_by_isize() {
            return None;
        }

        let x = pos.x();
        let y = pos.y();
        if x >= 0 && x < self.width() as isize && y >= 0 && y < self.height() as isize {
            Some((y * self.width as isize + x) as usize)
        } else {
            None
        }
    }

    /// Builds a new grid with the same dimensions as self, but with each cell mapped to a new value.
    pub fn map_into<U>(self, f: impl FnMut(T) -> U) -> Grid<U> {
        let cells = self.cells.into_iter().map(f).collect();
        Grid {
            width: self.width,
            height: self.height,
            cells,
        }
    }
    /// Builds a new grid with the same dimensions as self, but with each cell mapped to a new value.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        let cells = self.cells.iter().map(f).collect();
        Grid {
            width: self.width,
            height: self.height,
            cells,
        }
    }

    /// Combines two grids into a newly allocated grid, through a provided function, cell by cell.
    /// Supplied function is only invoked when the dimensions match.
    /// Returns an error if the dimensions of the two grids do not match.
    pub fn try_zip_with<U, V>(
        &self,
        other: &Grid<U>,
        mut f: impl FnMut(&T, &U) -> V,
    ) -> Result<Grid<V>, GridError> {
        if self.width() != other.width() || self.height() != other.height() {
            return Err(GridError::DimensionMismatch {
                width1: self.width(),
                height1: self.height(),
                width2: other.width(),
                height2: other.height(),
            });
        }

        Grid::<V>::try_from_iter(
            self.width(),
            self.height(),
            self.iter().zip(other.iter()).map(|(a, b)| f(a, b)),
        )
    }

    /// Retrieves a value from the grid, if the provided position is within the grid boundaries.
    /// Returns None if the position is outside the grid boundaries.
    #[must_use]
    pub fn get<U: GridIndex>(&self, pos: U) -> Option<&T> {
        Some(&self.cells[self.offset(pos)?])
    }

    /// Retrieves a value from the grid, wrapping around the edges if necessary.
    /// Panics if the position is not representable by an isize or if the grid is empty.
    #[must_use]
    pub fn get_wrapped<U: GridIndex>(&self, pos: U) -> &T {
        let wrapped = self.wrap(pos);
        &self.cells[self.offset(wrapped).unwrap()]
    }

    /// Retrieves a mutable value from the grid, if the provided position is within the grid boundaries.
    /// Returns None if the position is outside the grid boundaries.
    #[must_use]
    pub fn get_mut<U: GridIndex>(&mut self, pos: U) -> Option<&mut T> {
        let offset = self.offset(pos)?;
        Some(&mut self.cells[offset])
    }

    /// Retrieves a mutable value from the grid, wrapping around the edges if necessary.
    /// Panics if the position is not representable by an isize.
    #[must_use]
    pub fn get_wrapped_mut<U: GridIndex>(&mut self, pos: U) -> &mut T {
        let wrapped = self.wrap(pos);
        let offset = self.offset(wrapped).unwrap();
        &mut self.cells[offset]
    }

    /// Checks if the provided position is within the grid boundaries.
    /// Returns false if the position is not representable by an isize or is outside the grid boundaries.
    #[must_use]
    pub fn in_bounds<U: GridIndex>(&self, pos: U) -> bool {
        if !pos.is_representable_by_isize() {
            return false;
        }

        let x = pos.x();
        let y = pos.y();
        x >= 0 && (x < self.width() as isize) && y >= 0 && y < (self.height() as isize)
    }

    pub fn fill(&mut self, value: T)
    where
        T: Clone,
    {
        self.cells.fill(value);
    }
}

// ================================
// Row-major iterators without coordinates

impl<T> Grid<T> {
    /// Iterates over the cells of the grid.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    /// Iterates over the mutable cells of the grid.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.cells.iter_mut()
    }
}

// ================================
// Row-major iterators with coordinates

impl<T> Grid<T> {
    /// Returns an iterator over the grid with coordinates.
    pub fn iter_with_coordinates(&self) -> CoordinateIter<'_, T> {
        CoordinateIter {
            grid: self,
            index: 0,
        }
    }

    /// Returns a mutable iterator over the grid with coordinates.
    pub fn iter_with_coordinates_mut(&mut self) -> CoordinateIterMut<'_, T> {
        CoordinateIterMut {
            width: self.width,
            cells: self.cells.iter_mut().enumerate(),
        }
    }
}

pub struct CoordinateIter<'a, T> {
    grid: &'a Grid<T>,
    index: usize,
}

impl<'a, T> Iterator for CoordinateIter<'a, T> {
    type Item = (Coordinate, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.grid.cells.len() {
            return None;
        }
        let x = self.index % self.grid.width;
        let y = self.index / self.grid.width;
        let coord = Coordinate::new(x as isize, y as isize);
        let cell = &self.grid.cells[self.index];
        self.index += 1;
        Some((coord, cell))
    }
}

impl<'a, T> ExactSizeIterator for CoordinateIter<'a, T> {
    fn len(&self) -> usize {
        self.grid.cells.len() - self.index
    }
}

pub struct CoordinateIterMut<'a, T> {
    width: usize,
    cells: std::iter::Enumerate<std::slice::IterMut<'a, T>>,
}

impl<'a, T> Iterator for CoordinateIterMut<'a, T> {
    type Item = (Coordinate, &'a mut T);

    fn next(&mut self) -> Option<Self::Item> {
        let (i, cell) = self.cells.next()?;
        let coord = Coordinate::new((i % self.width) as isize, (i / self.width) as isize);
        Some((coord, cell))
    }
}

impl<'a, T> ExactSizeIterator for CoordinateIterMut<'a, T> {
    fn len(&self) -> usize {
        self.cells.len()
    }
}

// ================================
// Row- and Column-level accessors

impl<'a, T> Grid<T> {
    pub fn row(&'a self, row: usize) -> GridView<'a, T> {
        GridView {
            cells: &self.cells[row * self.width..(row + 1) * self.width],
            stride: 1,
        }
    }

    pub fn column(&'a self, col: usize) -> GridView<'a, T> {
        GridView {
            cells: &self.cells[col..=self.width * (self.height - 1) + col],
            stride: self.width,
        }
    }
}

pub struct GridView<'a, T> {
    cells: &'a [T],
    stride: usize,
}

pub struct GridViewIterator<'a, T> {
    cells: &'a [T],
    stride: usize,

    index: usize,
    index_rev: usize,
}

impl<'a, T> GridView<'a, T> {
    pub fn get(&self, index: usize) -> Option<&T> {
        // Out of bounds check.
        if index >= self.cells.len().div_ceil(self.stride) {
            return None;
        }
        Some(&self.cells[index * self.stride])
    }
    pub fn iter(&'a self) -> GridViewIterator<'a, T> {
        GridViewIterator {
            cells: self.cells,
            stride: self.stride,

            index: 0,
            index_rev: self.len(),
        }
    }
    pub fn len(&self) -> usize {
        self.cells.len().div_ceil(self.stride)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a, T> IntoIterator for GridView<'a, T> {
    type Item = &'a T;
    type IntoIter = GridViewIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        GridViewIterator {
            cells: self.cells,
            stride: self.stride,

            index: 0,
            index_rev: self.len(),
        }
    }
}

impl<T> Index<usize> for GridView<'_, T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        assert!(
            index < self.cells.len().div_ceil(self.stride),
            "Index out of bounds"
        );
        &self.cells[index * self.stride]
    }
}

impl<'a, T> Iterator for GridViewIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.index;
        if idx >= self.index_rev {
            return None;
        }

        if idx * self.stride >= self.cells.len() {
            return None;
        }
        self.index += 1;
        Some(&self.cells[idx * self.stride])
    }
}

impl<'a, T> DoubleEndedIterator for GridViewIterator<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.index >= self.index_rev {
            return None;
        }
        self.index_rev -= 1;

        Some(&self.cells[self.index_rev * self.stride])
    }
}

impl<'a, T> ExactSizeIterator for GridViewIterator<'a, T> {
    fn len(&self) -> usize {
        self.index_rev - self.index
    }
}

// ================================
// Grid indexing and mutable indexing implementations.

/// Indexing into the grid.
/// Panics if the position is not contained within the grid.
impl<T, U> Index<U> for Grid<T>
where
    U: GridIndex,
{
    type Output = T;

    fn index(&self, position: U) -> &Self::Output {
        self.get(position).expect("Index outside grid")
    }
}

// Mutable indexing into the grid. This requires the grid position to be valid
impl<T, U> IndexMut<U> for Grid<T>
where
    U: GridIndex,
{
    fn index_mut(&mut self, position: U) -> &mut Self::Output {
        self.get_mut(position).expect("Index outside grid")
    }
}

impl<T> Grid<T> {}

impl<T> TryFrom<Vec<Vec<T>>> for Grid<T> {
    type Error = GridError;

    /// Creates a new Grid from a nested vector of cells.
    ///
    /// Returns an error if the nested vector has jagged dimensions.
    ///
    /// Returns an empty grid if the nested vector has zero rows or if the first row is empty.
    fn try_from(v: Vec<Vec<T>>) -> Result<Self, Self::Error> {
        // A nested vector of zero rows, or with empty rows, has no cells to store.
        let Some(new_width) = v.first().map(Vec::len) else {
            return Ok(Self {
                width: 0,
                height: v.len(),
                cells: Vec::new(),
            });
        };

        if let Some(bad_row_idx) = v.iter().enumerate().find_map(|(idx, row)| {
            if row.len() != new_width {
                Some(idx)
            } else {
                None
            }
        }) {
            return Err(GridError::JaggedDimensions {
                row: bad_row_idx,
                expected: new_width,
                actual: v[bad_row_idx].len(),
            });
        }

        let new_height = v.len();
        let new_capacity =
            new_height
                .checked_mul(new_width)
                .ok_or(GridError::CapacityExceeded {
                    width: new_width,
                    height: new_height,
                })?;

        let mut cells = Vec::<T>::with_capacity(new_capacity);
        for row in v {
            cells.extend(row);
        }

        Ok(Self {
            width: new_width,
            height: new_height,
            cells,
        })
    }
}

/// Implements parsing a grid of characters from a string. Each line represents a row in the grid.
/// Each line in the string becomes a row in the grid, and each character becomes a cell.
/// Trailing newlines are ignored.
impl<T> FromStr for Grid<T>
where
    T: From<char>,
{
    type Err = GridError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rows: Vec<Vec<T>> = s
            .lines()
            .map(|line| line.chars().map(|c| T::from(c)).collect())
            .collect();
        Grid::try_from(rows)
    }
}

impl<T> TryFrom<&str> for Grid<T>
where
    T: TryFrom<char>,
{
    type Error = GridError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let rows = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| T::try_from(c))
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ParseError)?;
        Grid::<T>::try_from(rows)
    }
}

impl<T> fmt::Display for Grid<T>
where
    char: From<T>,
    T: Copy,
{
    // If the cells can be converted to characters, display the grid as a 2D array of characters.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.height() {
            for x in 0..self.width() {
                let cell = &self.cells[self.offset((x, y)).unwrap()];
                let c: char = char::from(*cell);
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T> fmt::Debug for Grid<T>
where
    char: From<T>,
    T: Copy,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (self as &dyn fmt::Display).fmt(f)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_grid_new() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 3);
    }

    #[test]
    fn test_grid_new_fail_jagged() {
        let result = Grid::try_from(vec![vec!['a', 'b', 'c'], vec!['d', 'e']]);
        assert!(matches!(
            result,
            Err(GridError::JaggedDimensions {
                row: 1,
                expected: 3,
                actual: 2,
            })
        ));
    }
    #[test]
    fn test_grid_new_fail_jagged_empty_row() {
        let result = Grid::try_from(vec![vec![], vec!['d', 'e']]);
        assert!(matches!(
            result,
            Err(GridError::JaggedDimensions {
                row: 1,
                expected: 0,
                actual: 2,
            })
        ));
    }

    #[test]
    fn test_grid_from_str() {
        let s = "abc\ndef\nghi";
        let grid = Grid::<char>::from_str(s).unwrap();
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 3);
        assert_eq!(grid[(0, 0)], 'a');
        assert_eq!(grid[(1, 0)], 'b');
        assert_eq!(grid[(2, 0)], 'c');
        assert_eq!(grid[(0, 1)], 'd');
        assert_eq!(grid[(1, 1)], 'e');
        assert_eq!(grid[(2, 1)], 'f');
        assert_eq!(grid[(0, 2)], 'g');
        assert_eq!(grid[(1, 2)], 'h');
        assert_eq!(grid[(2, 2)], 'i');
    }

    #[test]
    fn test_grid_from_empty_str() {
        let grid = Grid::<char>::from_str("").unwrap();
        assert_eq!(grid.width(), 0);
        assert_eq!(grid.height(), 0);
        let grid = Grid::<char>::from_str("\r\n").unwrap();
        assert_eq!(grid.width(), 0);
        assert_eq!(grid.height(), 1);
    }

    #[test]
    fn test_grid_from_empty_str_trailing_newline() {
        let grid1 = Grid::<char>::from_str("ab\ncd").unwrap();
        let grid2 = Grid::<char>::from_str("ab\ncd\n").unwrap();
        assert_eq!(grid1, grid2);
    }

    /// An empty nested vector has zero width and zero height, and must not panic on height().
    #[test]
    fn test_grid_empty() {
        let grid = Grid::<char>::try_from(Vec::new()).unwrap();
        assert_eq!(grid.width(), 0);
        assert_eq!(grid.height(), 0);

        let grid = Grid::<char>::try_from(vec![Vec::new()]).unwrap();
        assert_eq!(grid.width(), 0);
        assert_eq!(grid.height(), 1);
    }

    #[test]
    fn test_grid_index() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();

        assert_eq!(grid[(0, 0)], 'a');
        assert_eq!(grid[(1, 0)], 'b');
        assert_eq!(grid[(2, 0)], 'c');
        assert_eq!(grid[(0, 1)], 'd');
        assert_eq!(grid[(1, 1)], 'e');
        assert_eq!(grid[(2, 1)], 'f');
        assert_eq!(grid[(0, 2)], 'g');
        assert_eq!(grid[(1, 2)], 'h');
        assert_eq!(grid[(2, 2)], 'i');
    }

    #[test]
    fn test_grid_get() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();
        assert_eq!(grid.get((0, 0)), Some(&'a'));
        assert_eq!(grid.get((1, 0)), Some(&'b'));
        assert_eq!(grid.get((2, 0)), Some(&'c'));
        assert_eq!(grid.get((0, 1)), Some(&'d'));
        assert_eq!(grid.get((1, 1)), Some(&'e'));
        assert_eq!(grid.get((2, 1)), Some(&'f'));
        assert_eq!(grid.get((0, 2)), Some(&'g'));
        assert_eq!(grid.get((1, 2)), Some(&'h'));
        assert_eq!(grid.get((2, 2)), Some(&'i'));

        assert_eq!(grid.get((3, 0)), None);
        assert_eq!(grid.get((0, 3)), None);
        assert_eq!(grid.get((3, 3)), None);

        assert_eq!(grid.get((0, -1)), None);
        assert_eq!(grid.get((-1, 0)), None);
        assert_eq!(grid.get((-1, -1)), None);
    }

    #[test]
    fn test_grid_entry() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();
        assert_eq!(grid.get((0, 0)), Some(&'a'));
        assert_eq!(grid.get((1, 0)), Some(&'b'));
        assert_eq!(grid.get((4, 0)), None);
    }

    #[test]
    fn test_grid_contains() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();
        assert!(grid.in_bounds((0, 0)));
        assert!(!grid.in_bounds((-1, 0)));
        assert!(!grid.in_bounds((3, 0)));
        assert!(!grid.in_bounds((0, -1)));
        assert!(!grid.in_bounds((0, 3)));
    }

    #[test]
    fn test_iter_pairs() {
        let grid = Grid::try_from(vec![vec!['a', 'b'], vec!['c', 'd']]).unwrap();
        let collected: Vec<(Coordinate, char)> = grid
            .iter_with_coordinates()
            .map(|(coord, cell)| (coord, *cell))
            .collect();

        assert_eq!(
            collected,
            vec![
                (Coordinate::new(0, 0), 'a'),
                (Coordinate::new(1, 0), 'b'),
                (Coordinate::new(0, 1), 'c'),
                (Coordinate::new(1, 1), 'd'),
            ]
        );
    }

    #[test]
    fn test_map_nonclone() {
        let grid = Grid::try_from(vec![vec![NonClone('a')]]).unwrap();

        let mapped = grid.map(|cell| NonClone((cell.0 as u8 + 1) as char));

        assert_eq!(mapped.width(), 1);
        assert_eq!(mapped.height(), 1);
        assert_eq!(mapped[(0, 0)].0, 'b');
    }

    #[test]
    fn test_transpose() {
        let grid = Grid::try_from(vec![vec!['a', 'b', 'c'], vec!['d', 'e', 'f']]).unwrap();

        let transposed = grid.transpose();

        assert_eq!(transposed.width(), 2);
        assert_eq!(transposed.height(), 3);

        assert_eq!(transposed[(0, 0)], 'a');
        assert_eq!(transposed[(0, 1)], 'b');
        assert_eq!(transposed[(0, 2)], 'c');
        assert_eq!(transposed[(1, 0)], 'd');
        assert_eq!(transposed[(1, 1)], 'e');
        assert_eq!(transposed[(1, 2)], 'f');
    }

    #[test]
    fn test_transpose_twice_empty() {
        let grid: Grid<char> = Grid::try_from(vec![vec![]]).unwrap();
        assert_eq!(grid.width(), 0);
        assert_eq!(grid.height(), 1);

        let transposed = grid.transpose().transpose();

        assert_eq!(transposed.width(), 0);
        assert_eq!(transposed.height(), 1);
    }

    struct NonClone(char);

    #[test]
    fn test_transpose_nonclone() {
        let grid = Grid::try_from(vec![vec![NonClone('a'), NonClone('b')]]).unwrap();
        let transposed = grid.transpose();

        assert_eq!(transposed.width(), 1);
        assert_eq!(transposed.height(), 2);

        assert_eq!(transposed[(0, 0)].0, 'a');
        assert_eq!(transposed[(0, 1)].0, 'b');
    }

    #[test]
    fn test_test_zip_with_mut() {
        let grid1 = Grid::<u8>::try_from_iter(3, 2, 1..=6).unwrap();
        let grid2 = Grid::<u8>::try_from_iter(3, 2, 1..=6).unwrap();

        let mut count = 0;
        let zipped = grid1
            .try_zip_with(&grid2, |a, b| {
                count += 1;
                a - b
            })
            .unwrap();

        assert_eq!(count, 6);

        assert_eq!(
            zipped,
            Grid::<u8>::try_from_iter(3, 2, [0, 0, 0, 0, 0, 0].iter().cloned()).unwrap()
        );
    }

    #[test]
    fn test_zip_with_dimension_flipped() {
        let grid1 = Grid::<u8>::try_from_iter(3, 2, 1..=6).unwrap();
        let grid2 = Grid::<u8>::try_from_iter(2, 3, 1..=6).unwrap();

        let result = grid1.try_zip_with(&grid2, |a, b| a + b);

        assert_eq!(
            result,
            Err(GridError::DimensionMismatch {
                width1: 3,
                height1: 2,
                width2: 2,
                height2: 3
            })
        );
    }

    #[test]
    fn test_row_iterator() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();

        let row_view = grid.row(1);
        assert_eq!(row_view[0], 'd');
        assert_eq!(row_view.len(), 3);
        assert_eq!(row_view.get(0), Some(&'d'));
        assert_eq!(row_view.get(3), None);

        let mut row_iter = row_view.iter();
        assert_eq!(row_iter.next(), Some(&'d'));
        assert_eq!(row_iter.next_back(), Some(&'f'));
        assert_eq!(row_iter.next(), Some(&'e'));
        assert_eq!(row_iter.next(), None);
        assert_eq!(row_iter.next_back(), None);
    }

    #[test]
    fn test_column_iterator() {
        let grid = Grid::try_from(vec![
            vec!['a', 'b', 'c'],
            vec!['d', 'e', 'f'],
            vec!['g', 'h', 'i'],
        ])
        .unwrap();

        let column_view = grid.column(1);
        assert_eq!(column_view[0], 'b');
        assert_eq!(column_view.len(), 3);
        assert_eq!(column_view.get(0), Some(&'b'));
        assert_eq!(column_view.get(3), None);

        let mut column_iter = column_view.iter();
        assert_eq!(column_iter.next(), Some(&'b'));
        assert_eq!(column_iter.next_back(), Some(&'h'));
        assert_eq!(column_iter.next(), Some(&'e'));
        assert_eq!(column_iter.next(), None);
        assert_eq!(column_iter.next_back(), None);
    }
}
