use advent_of_code::{Named, Runner, create_runner, named, read_input};
use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::{char, i32},
    combinator::{all_consuming, map},
    sequence::{preceded, separated_pair},
};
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
    instructions: HashMap<String, LocationInstruction>,
}

type LocationEvaluatorCache = HashMap<String, LocationCoordinate>;

impl LocationEvaluator {
    fn parse(input: Lines) -> Self {
        let instructions: HashMap<String, LocationInstruction> = input
            .map(|line| parse_location_line(line).unwrap())
            .collect();
        Self { instructions }
    }

    fn evaluate(&self, name: &str) -> LocationCoordinate {
        let mut cache = HashMap::new();
        self.evaluate_cached(name, &mut cache)
    }

    fn evaluate_cached(
        &self,
        name: &str,
        cache: &mut LocationEvaluatorCache,
    ) -> LocationCoordinate {
        if let Some(&value) = cache.get(name) {
            value
        } else {
            let value = self.evaluate_internal(name, cache);
            cache.insert(name.to_string(), value);
            value
        }
    }

    fn evaluate_internal(
        &self,
        name: &str,
        cache: &mut LocationEvaluatorCache,
    ) -> LocationCoordinate {
        match self.instructions.get(name) {
            Some(LocationInstruction::At(v)) => *v,
            Some(LocationInstruction::Offset(offset, other)) => {
                self.evaluate_cached(other, cache) + *offset
            }
            Some(LocationInstruction::Between(a, b)) => {
                (self.evaluate_cached(a, cache) + self.evaluate_cached(b, cache)) / 2
            }
            None => panic!("no instruction for {name}"),
        }
    }
}

fn part1(input: Lines) -> String {
    let evaluator = LocationEvaluator::parse(input);
    let shovel = evaluator.evaluate("SHOVEL");
    format!("{},{}", shovel.x, shovel.y)
}

fn part2(input: Lines) -> String {
    input.take(0).count().to_string()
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
        verify!(part2, input, "0");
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
