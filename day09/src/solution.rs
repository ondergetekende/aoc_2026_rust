use aoc_grid::{
    Coordinate,
    Direction::{self},
    Grid,
};

use crate::{
    puzzle::{PuzzleInput, Tile},
    solution::NeighborType::{Empty, Obstr, Trace},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NeighborType {
    Obstr,
    Trace,
    Empty,
}

const fn get_connected_neighbors(tile: Tile) -> &'static [Direction] {
    match tile {
        Tile::TraceV => &[Direction::Up, Direction::Down],
        Tile::TraceH => &[Direction::Left, Direction::Right],
        Tile::TraceBL => &[Direction::Down, Direction::Left],
        Tile::TraceBR => &[Direction::Down, Direction::Right],
        Tile::TraceTR => &[Direction::Up, Direction::Right],
        Tile::TraceTL => &[Direction::Up, Direction::Left],

        // An empty tile _could_ connect back in any direction
        Tile::Empty => &[
            Direction::Down,
            Direction::Right,
            Direction::Up,
            Direction::Left,
        ],
        _ => &[],
    }
}

fn classify_neigbours(grid: &Grid<Tile>, coord: Coordinate) -> [NeighborType; 4] {
    let mut res = [NeighborType::Empty; 4];
    for (i, &d) in Direction::CARDINAL_4.iter().enumerate() {
        let neigbour_pos = coord + d;
        let neighbour = *grid.get(neigbour_pos).unwrap_or(&Tile::Obstruction);

        res[i] = match (i, neighbour) {
            (_, Tile::Empty) => Empty,
            (0, Tile::TraceV) | (0, Tile::TraceBL) | (0, Tile::TraceBR) => Trace,
            (1, Tile::TraceH) | (1, Tile::TraceBL) | (1, Tile::TraceTL) => Trace,
            (2, Tile::TraceV) | (2, Tile::TraceTL) | (2, Tile::TraceTR) => Trace,
            (3, Tile::TraceH) | (3, Tile::TraceTR) | (3, Tile::TraceBR) => Trace,
            _ => Obstr,
        }
    }
    res
}

fn compute_printing_time(grid: &Grid<Tile>) -> i128 {
    grid.iter_with_coordinates()
        .map(|(coord, tile)| {
            (
                coord,
                match tile {
                    Tile::TraceV => 2,
                    Tile::TraceH => 3,
                    Tile::TraceBR => 5,
                    Tile::TraceBL => 7,
                    Tile::TraceTR => 11,
                    Tile::TraceTL => 13,
                    _ => 0,
                },
            )
        })
        .map(|(coord, time)| (1 + coord.y as i128 + coord.x as i128 * 1000) * time)
        .sum()
}

fn derive_blank(grid: &Grid<Tile>, coord: Coordinate) -> Option<Tile> {
    let neighbours = classify_neigbours(grid, coord);

    match neighbours {
        // top, right, bott, left
        [Obstr, Obstr, _, _] => Some(Tile::TraceBL),
        [_, Obstr, Obstr, _] => Some(Tile::TraceTL),
        [Obstr, _, _, Obstr] => Some(Tile::TraceBR),
        [_, _, Obstr, Obstr] => Some(Tile::TraceTR),

        [Obstr, _, Obstr, _] => Some(Tile::TraceH),
        [_, Obstr, _, Obstr] => Some(Tile::TraceV),

        [Trace, Trace, _, _] => Some(Tile::TraceTR),
        [Trace, _, _, Trace] => Some(Tile::TraceTL),
        [_, Trace, Trace, _] => Some(Tile::TraceBR),
        [_, _, Trace, Trace] => Some(Tile::TraceBL),

        [Trace, _, Trace, _] => Some(Tile::TraceV),
        [_, Trace, _, Trace] => Some(Tile::TraceH),
        _ => None,
    }
}

fn derive_blanks(grid: &mut Grid<Tile>) {
    loop {
        let changes = grid
            .iter_with_coordinates()
            .filter(|(_, tile)| **tile == Tile::Empty)
            .filter_map(|(coord, _tile)| derive_blank(grid, coord).map(|t| (coord, t)))
            .collect::<Vec<_>>();

        if !changes.is_empty() {
            for (coord, tile) in changes.into_iter() {
                grid[coord] = tile;
            }
        } else {
            break;
        }
    }
}

pub fn derive_blanks_recurse(grid: &mut Grid<Tile>, at: Coordinate) {
    for d in Direction::CARDINAL_4 {
        let neighbour_pos = at + d;
        if grid.get(neighbour_pos) == Some(&Tile::Empty)
            && let Some(t) = derive_blank(grid, neighbour_pos)
        {
            grid[neighbour_pos] = t;
            derive_blanks_recurse(grid, neighbour_pos);
        }
    }
}

/// Determines if the grid is valid. If that can be determined with certainty, returns true if valid
fn validate_grid(grid: &Grid<Tile>) -> bool {
    grid.iter_with_coordinates()
        .find(|&(coord, &tile)| {
            if tile == Tile::Obstruction {
                return false;
            }
            let neighbours = classify_neigbours(grid, coord);

            if tile == Tile::Empty {
                // Empty tiles are invalid if they have either 3 traces or 3 obstructions as their neighbours

                // At most 2 traces around a tile, otherwise we'd have a junction
                if neighbours.iter().filter(|&n| *n == Trace).count() > 2 {
                    // println!("junction at {:?}", coord);
                    return true;
                }

                // At most 2 obstructions around a tile, otherwise we'd have dead end
                if neighbours.iter().filter(|&n| *n == Obstr).count() > 2 {
                    // println!("deadend at {:?}", coord);
                    return true;
                }
            } else if tile != Tile::Obstruction {
                // check that all connected neighbours are either empty or connect back.
                let outgoing = get_connected_neighbors(tile);

                if neighbours
                    .iter()
                    .enumerate()
                    .find(|(idx, conn)| {
                        let dir = Direction::CARDINAL_4[*idx];
                        *conn == &Trace && !outgoing.contains(&dir)
                    })
                    .is_some()
                {
                    // println!("partial_conn at {:?}", coord);
                    return true;
                }
            }
            false
        })
        .is_none()
}
/// Determines if the grid is valid. If that can be determined with certainty, returns Some(true/false)
/// Expected cycle length is used to check for complete cycles
fn find_cycle(grid: &Grid<Tile>) -> Option<usize> {
    let mut tiles_to_cyclecheck = grid.map(|&t| t != Tile::Obstruction && t != Tile::Empty);

    while let Some((initial_coord, _)) = tiles_to_cyclecheck
        .iter_with_coordinates()
        .find(|&(_coord, &need_check)| need_check)
    {
        let mut len = 0;
        let mut last_dir = Direction::Down; // Doesn't matter for the first tile
        let mut coord = initial_coord;
        loop {
            if !grid.in_bounds(coord) {
                // println!("coord: {:?}", coord);
                // println!("{}", grid);
                panic!("out of bounds")
            }

            tiles_to_cyclecheck[coord] = false;

            let next_dir = match grid[coord] {
                Tile::TraceH => {
                    if last_dir == Direction::Right {
                        Some(Direction::Right)
                    } else {
                        Some(Direction::Left)
                    }
                }
                Tile::TraceV => {
                    if last_dir == Direction::Down {
                        Some(Direction::Down)
                    } else {
                        Some(Direction::Up)
                    }
                }
                Tile::TraceTR => {
                    if last_dir == Direction::Down {
                        Some(Direction::Right)
                    } else {
                        Some(Direction::Up)
                    }
                }
                Tile::TraceTL => {
                    if last_dir == Direction::Down {
                        Some(Direction::Left)
                    } else {
                        Some(Direction::Up)
                    }
                }
                Tile::TraceBR => {
                    if last_dir == Direction::Up {
                        Some(Direction::Right)
                    } else {
                        Some(Direction::Down)
                    }
                }
                Tile::TraceBL => {
                    if last_dir == Direction::Up {
                        Some(Direction::Left)
                    } else {
                        Some(Direction::Down)
                    }
                }
                Tile::Obstruction => unreachable!("obstruction connected to trace"),
                Tile::Empty => break,
            };
            if let Some(next_dir) = next_dir {
                coord += next_dir;
                last_dir = next_dir;
                len += 1;
            } else {
                break;
            }

            if coord == initial_coord {
                // println!("cycle complete at {:?}\n{}", coord, grid);
                return Some(len);
            }
        }
    }
    None
}

fn backtrack_grid(grid: Grid<Tile>, expected_cycle: usize) -> Option<Grid<Tile>> {
    let empty_coordinates = grid
        .iter_with_coordinates()
        .filter(|&(_, tile)| *tile == Tile::Empty)
        .map(|(coord, _)| coord)
        .collect::<Vec<_>>();

    for coord in empty_coordinates {
        let valid_tiles = [
            Tile::TraceH,
            Tile::TraceV,
            Tile::TraceTR,
            Tile::TraceTL,
            Tile::TraceBR,
            Tile::TraceBL,
        ];

        let neighbours = classify_neigbours(&grid, coord);

        let expected_traces = neighbours
            .iter()
            .enumerate()
            .filter_map(|(idx, n)| {
                if *n == Trace {
                    Some(Direction::Up.rotate_clockwise_4(idx as isize))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        for tile in valid_tiles {
            let connection = get_connected_neighbors(tile);
            if !expected_traces.iter().all(|d| connection.contains(d)) {
                continue;
            }

            if connection
                .iter()
                // HACK: using dir as index into neighbours. This is valid because that's the way dir enum is layed out
                .all(|&dir| neighbours[(dir as usize) / 2] != Obstr)
            {
                let mut subgrid = grid.clone();
                subgrid[coord] = tile;
                derive_blanks_recurse(&mut subgrid, coord);
                // println!("recursing after selecing tile at {:?}", coord);
                // println!("{}", subgrid);

                if !validate_grid(&subgrid) {
                    continue;
                }

                let is_done = subgrid.iter().any(|&t| t == Tile::Empty);
                if is_done && let Some(cycle) = find_cycle(&subgrid) {
                    if cycle != expected_cycle {
                        continue;
                    }
                    return Some(subgrid);
                }

                if let Some(solution) = backtrack_grid(subgrid, expected_cycle) {
                    return Some(solution);
                }
            }
        }
    }

    if validate_grid(&grid) && find_cycle(&grid) == Some(expected_cycle) {
        Some(grid)
    } else {
        None
    }
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut grid = input.grid;

    debug_assert!(validate_grid(&grid));

    derive_blanks(&mut grid);
    debug_assert!(validate_grid(&grid));

    Some(compute_printing_time(&grid).to_string())
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let mut grid = input.grid;
    derive_blanks(&mut grid);

    let expected_cycle_length =
        grid.width() * grid.height() - grid.iter().filter(|&&t| t == Tile::Obstruction).count();

    let grid = backtrack_grid(grid, expected_cycle_length).expect("Puzzle should have a solution");

    Some(compute_printing_time(&grid).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::trivial_input(include_str!("../inputs/trivial_input.txt"), "50104")]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "1853455")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "7972978718")]
    fn test_solve_part_1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input).unwrap_or("UNSOLVED".to_string()), solution);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input_solved.txt"),true)]
    #[case::example_input_p2(include_str!("../inputs/example_part2_solved.txt"), true)]
    fn test_validate(#[case] input: &str, #[case] expected: bool) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");
        let grid = input.grid;
        assert!(validate_grid(&grid) == expected);
    }

    #[rstest]
    #[case::example_input_p2(include_str!("../inputs/example_part2.txt"), "662985")]
    #[case::example_input_p2_s(include_str!("../inputs/example_part2_solved.txt"), "662985")]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "2663193")]
    #[case::example_input_s(include_str!("../inputs/example_input_solved.txt"), "2663193")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "8699919838")]
    fn test_solve_part_2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part2(input).unwrap_or("UNSOLVED".to_string()), solution);
    }
}
