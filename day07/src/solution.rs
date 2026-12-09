use std::collections::HashMap;

use aoc_grid::Coordinate;

use crate::puzzle::{Identifier, LocationRule, PuzzleInput};

struct ItemResolver {
    rules: HashMap<Identifier, Vec<LocationRule>>,
    resolved: HashMap<Identifier, Coordinate>,
}

impl ItemResolver {
    fn new(base_rules: &Vec<(Identifier, LocationRule)>) -> Self {
        let mut rule_lookup = HashMap::<Identifier, Vec<LocationRule>>::new();

        for (name, rule) in base_rules {
            let entry_rules = rule_lookup.entry(*name).or_default();
            entry_rules.push(rule.clone());
        }

        Self {
            rules: rule_lookup,
            resolved: HashMap::new(),
        }
    }

    fn resolve(&mut self, name: Identifier) -> Option<Coordinate> {
        if let Some(coord) = self.resolved.get(&name) {
            return Some(*coord);
        }

        let applicable_rules = self.rules.get(&name)?;

        let mut result: Option<Coordinate> = None;
        for rule in applicable_rules.clone() {
            println!(" - Considering {name} {rule}");
            match rule {
                LocationRule::Exact { coord } => {
                    result = Some(coord);
                }
                LocationRule::Relative { coord, rel } => {
                    if let Some(rel_coord) = self.resolve(rel) {
                        result = Some(rel_coord + coord);
                        break;
                    }
                }
                LocationRule::Between { rel } => {
                    if let Some(c2) = self.resolve(rel[0])
                        && let Some(c1) = self.resolve(rel[1])
                    {
                        result = Some(Coordinate {
                            x: (c1.x + c2.x) / 2,
                            y: (c1.y + c2.y) / 2,
                        });
                        break;
                    }
                }
            }
        }

        if let Some(r) = result {
            self.resolved.insert(name, r);
            println!("Resolved {name}");
        } else {
            println!("Failed to resolve {name}");
        }

        result
    }
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut resolver = ItemResolver::new(&input.rules);

    let result = resolver
        .resolve("SHOVEL".into())
        .expect("Puzzle should be resolvable");

    Some(format!("{:?},{:?}", result.x, result.y))
}

pub fn part2(_input: PuzzleInput) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "10185,13797")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::example_input(include_str!("../inputs/input.txt"), "17140,14715")]
    fn test_solve(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let actual_solution = solution::part1(input);

        assert_eq!(actual_solution.unwrap_or("UNSOLVED".to_string()), solution);
    }
}
