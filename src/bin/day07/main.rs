use advent_of_code::{Named, Runner, create_runner, named, read_input};
use faer::Side;
use faer::prelude::*;
use faer::sparse::*;
use glam::IVec2;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::{char, i32},
    combinator::{all_consuming, map},
    sequence::{preceded, separated_pair},
};
use std::iter;
use std::ops::Add;
use std::{collections::HashMap, str::Lines};

type LocationCoordinate = IVec2;

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocationInstruction {
    At(LocationCoordinate),
    Offset(LocationCoordinate, String),
    Between(String, String),
}

/// uppercase letters only, like `A` or `SHOVEL`
fn parse_location_name(input: &str) -> IResult<&str, String> {
    map(take_while1(|c: char| c.is_ascii_uppercase()), |s: &str| {
        s.to_string()
    })
    .parse(input)
}

/// `10606,13707` or `+17,-161`
fn parse_location_coordinate(input: &str) -> IResult<&str, LocationCoordinate> {
    map(separated_pair(i32, char(','), i32), |(x, y)| {
        LocationCoordinate::new(x, y)
    })
    .parse(input)
}

fn parse_location_instruction(input: &str) -> IResult<&str, LocationInstruction> {
    alt((
        map(
            preceded(tag("at "), parse_location_coordinate),
            LocationInstruction::At,
        ),
        map(
            separated_pair(
                parse_location_coordinate,
                tag(" from "),
                parse_location_name,
            ),
            |(offset, id)| LocationInstruction::Offset(offset, id),
        ),
        map(
            preceded(
                tag("between "),
                separated_pair(parse_location_name, tag(" and "), parse_location_name),
            ),
            |(a, b)| LocationInstruction::Between(a, b),
        ),
    ))
    .parse(input)
}

fn parse_location_line(
    input: &str,
) -> Result<(String, LocationInstruction), nom::Err<nom::error::Error<&str>>> {
    all_consuming(separated_pair(
        parse_location_name,
        tag(" is "),
        parse_location_instruction,
    ))
    .parse_complete(input.trim())
    .map(|(_remaining, result)| result)
}

struct LocationEvaluator {
    instructions: HashMap<String, Vec<LocationInstruction>>,
}

#[derive(Debug)]
struct UndefinedLocation {
    names: Vec<String>,
}

impl UndefinedLocation {
    fn new(name: String) -> Self {
        let names = vec![name];
        Self { names }
    }
}

impl Add for UndefinedLocation {
    type Output = UndefinedLocation;

    fn add(self, rhs: Self) -> Self::Output {
        let names = self
            .names
            .into_iter()
            .chain(rhs.names)
            .sorted()
            .dedup()
            .collect();
        Self::Output { names }
    }
}

type LocationValues = HashMap<String, LocationCoordinate>;

struct CoordEquation {
    variables: Vec<(i32, String)>,
    constant: LocationCoordinate,
}

impl LocationEvaluator {
    fn parse(input: Lines) -> Self {
        let instructions = input
            .map(|line| parse_location_line(line).unwrap())
            .into_group_map();
        Self { instructions }
    }

    fn evaluate(&self, name: &str) -> Result<LocationCoordinate, UndefinedLocation> {
        let values = iter::successors(
            Some((self.instructions.clone(), HashMap::new())),
            |(old_instructions, old_values)| {
                if old_values.contains_key(name) {
                    None
                } else {
                    let new_values: HashMap<String, LocationCoordinate> = old_instructions
                        .iter()
                        .filter_map(|(name, instructions)| {
                            self.evaluate_instructions(instructions, old_values)
                                .ok()
                                .map(|value| (name.clone(), value))
                        })
                        .chain(old_values.iter().map(|(k, v)| (k.clone(), *v)))
                        .collect();
                    let new_instructions = old_instructions
                        .iter()
                        .filter(|(name, _instructions)| !new_values.contains_key(*name))
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    if new_values.len() > old_values.len() {
                        Some((new_instructions, new_values))
                    } else {
                        None
                    }
                }
            },
        )
        .last()
        .unwrap()
        .1;
        Self::get_value(&values, name)
    }

    fn evaluate_instructions(
        &self,
        instructions: &[LocationInstruction],
        values: &LocationValues,
    ) -> Result<LocationCoordinate, UndefinedLocation> {
        instructions
            .iter()
            .map(|instruction| self.evaluate_instruction(instruction, values))
            .reduce(|a, b| match (a, b) {
                (Ok(a), _) => Ok(a),
                (_, Ok(b)) => Ok(b),
                (Err(a), Err(b)) => Err(a + b),
            })
            .unwrap()
    }

    fn get_value(
        values: &LocationValues,
        name: &str,
    ) -> Result<LocationCoordinate, UndefinedLocation> {
        values
            .get(name)
            .ok_or_else(|| UndefinedLocation::new(name.to_string()))
            .cloned()
    }

    fn evaluate_instruction(
        &self,
        instruction: &LocationInstruction,
        values: &LocationValues,
    ) -> Result<LocationCoordinate, UndefinedLocation> {
        Ok(match instruction {
            LocationInstruction::At(v) => *v,
            LocationInstruction::Offset(offset, other) => Self::get_value(values, other)? + *offset,
            LocationInstruction::Between(a, b) => {
                (Self::get_value(values, a)? + Self::get_value(values, b)?) / 2
            }
        })
    }

    fn equations(&self) -> Vec<CoordEquation> {
        self.instructions
            .iter()
            .flat_map(|(name, instructions)| {
                instructions.iter().map(|instruction| {
                    match instruction {
                        LocationInstruction::At(v) => {
                            // name = v
                            CoordEquation {
                                variables: vec![(1, name.clone())],
                                constant: *v,
                            }
                        }
                        LocationInstruction::Offset(offset, other) => {
                            // name = other + offset
                            // name - other = offset
                            CoordEquation {
                                variables: vec![(1, name.clone()), (-1, other.clone())],
                                constant: *offset,
                            }
                        }
                        LocationInstruction::Between(a, b) => {
                            // name = (a + b) / 2
                            // 2 * name = a + b
                            // 2 * name - a - b = 0
                            CoordEquation {
                                variables: vec![
                                    (2, name.clone()),
                                    (-1, a.clone()),
                                    (-1, b.clone()),
                                ],
                                constant: LocationCoordinate::ZERO,
                            }
                        }
                    }
                })
            })
            .collect()
    }
}

fn part1(input: Lines) -> String {
    let evaluator = LocationEvaluator::parse(input);
    let shovel = evaluator.evaluate("SHOVEL").unwrap();
    format!("{},{}", shovel.x, shovel.y)
}

fn get_variable_indices(equations: &[CoordEquation]) -> HashMap<String, usize> {
    equations
        .iter()
        .flat_map(|eq| eq.variables.iter().map(|(_, name)| name))
        .unique()
        .sorted()
        .enumerate()
        .map(|(index, name)| (name.to_owned(), index))
        .collect()
}

/**
 * Construct A * x = b, where the columns of A are the variables and the rows are the equations.
 */
fn solve_equation_matrix(equations: &[CoordEquation], answer: &str) -> LocationCoordinate {
    let variable_indices = &get_variable_indices(equations);
    type MatrixNumber = f64;
    let entries = &equations
        .iter()
        .enumerate()
        .flat_map(|(eq_index, eq)| {
            eq.variables.iter().map(move |(factor, name)| {
                Triplet::new(eq_index, variable_indices[name], *factor as MatrixNumber)
            })
        })
        .collect_vec();
    let a = SparseColMat::<usize, MatrixNumber>::try_new_from_triplets(
        equations.len(),
        variable_indices.len(),
        entries,
    )
    .unwrap();
    let b = Mat::from_fn(equations.len(), 2, |r, c| {
        equations[r].constant[c] as MatrixNumber
    });

    // solve linear equations using cholesky decomposition
    // I looked this up but I don't understand it
    let at = a.transpose().to_col_major().unwrap();
    let aat = &a * &at;
    let y = aat
        .sp_cholesky(Side::Lower)
        .expect("linearly independent equations")
        .solve(&b);
    let x = &at * &y;

    let answer_index = variable_indices[answer];
    LocationCoordinate::new(
        x[(answer_index, 0)].round() as i32,
        x[(answer_index, 1)].round() as i32,
    )
}

fn part2(input: Lines) -> String {
    let evaluator = LocationEvaluator::parse(input);
    let equations = evaluator.equations();
    let x = solve_equation_matrix(&equations, "X");
    format!("{},{}", x.x, x.y)
}

fn main() {
    let input = &read_input!();
    let runner: &Runner = create_runner!();
    runner.run(named!(part1), input);
    runner.run(named!(part2), input);
}

#[cfg(test)]
mod tests {
    use super::LocationInstruction::*;
    use super::*;
    use advent_of_code::verify;
    use rstest::rstest;

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "10185,13797");
    }

    #[rstest]
    #[case("A is at 10606,13707", ("A".to_string(), At(LocationCoordinate::new(10606, 13707))))]
    #[case("B is +17,-161 from A", ("B".to_string(), Offset(LocationCoordinate::new(17, -161), "A".to_string())))]
    #[case("SHOVEL is between F and C", ("SHOVEL".to_string(), Between("F".to_string(), "C".to_string())))]
    fn parse(#[case] input: &str, #[case] expected: (String, LocationInstruction)) {
        assert_eq!(parse_location_line(input).unwrap(), expected);
    }

    #[test]
    fn parse_error() {
        assert!(parse_location_line("A is at 1,2 extra").is_err());
    }
}
