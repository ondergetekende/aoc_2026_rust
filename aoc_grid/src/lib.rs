//! Grid module
//! A grid is a 2D array of cells, where each cell can be accessed by its x and y coordinates.
//! For any type that can be turned into a char, it provides a convenient way to print the grid.
//!
//! Example with a char:
//!
//! ```
//! use aoc_grid::{Grid};
//!
//! let mut grid = Grid::new_with_default(3, 2, '.');
//!
//! grid[(2, 0)] = 'a';
//!
//! let transposed = grid.transpose();
//!
//! print!("{transposed}");
//!
//! ```
//!
//! prints the transposed grid to the console.
//!
//! ```text
//! ..
//! ..
//! a.
//! ```

pub mod coordinate;
pub mod direction;
pub mod grid;
pub mod grid_index;

// Main exports
pub use coordinate::Coordinate;
pub use direction::Direction;
pub use grid::Grid;
pub use grid_index::GridIndex;
