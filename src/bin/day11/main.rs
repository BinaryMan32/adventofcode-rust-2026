use advent_of_code::{Named, Runner, create_runner, named, read_input};
use lazy_regex::regex_switch;
use std::str::{FromStr, Lines};

type Number = i64;

#[derive(Debug, PartialEq)]
enum Condition {
    LessThan(Number),
    GreaterThan(Number),
}

impl Condition {
    fn check(&self, acc: Number) -> bool {
        match self {
            Condition::LessThan(num) => acc < *num,
            Condition::GreaterThan(num) => acc > *num,
        }
    }
}

impl FromStr for Condition {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        regex_switch!(s,
            r"^acc < (?<num>-?[0-9]+)$" => Ok(Self::LessThan(num.parse().expect("number"))),
            r"^acc > (?<num>-?[0-9]+)$" => Ok(Self::GreaterThan(num.parse().expect("number"))),
        )
        .unwrap_or(Err(()))
    }
}

#[derive(Debug, PartialEq)]
enum Operation {
    Add(Number),
    Subtract(Number),
}

impl Operation {
    fn run(&self, acc: Number) -> Number {
        match self {
            Operation::Add(num) => acc + num,
            Operation::Subtract(num) => num - acc,
        }
    }
}

impl FromStr for Operation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        regex_switch!(s,
            r"^acc = acc \+ (?<num>-?[0-9]+)$" => Ok(Self::Add(num.parse().expect("number"))),
            r"^acc = (?<num>-?[0-9]+) - acc$" => Ok(Self::Subtract(num.parse().expect("number"))),
        )
        .unwrap_or(Err(()))
    }
}

#[derive(Debug, PartialEq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn run(&self, acc: Number) -> Number {
        if self
            .condition
            .as_ref()
            .is_none_or(|condition| condition.check(acc))
        {
            self.operation.run(acc)
        } else {
            acc
        }
    }
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((operation, condition)) = s.split_once(" if ") {
            let operation = Operation::from_str(operation)?;
            let condition = Some(Condition::from_str(condition)?);
            Ok(Self {
                operation,
                condition,
            })
        } else {
            let operation = Operation::from_str(s)?;
            let condition = None;
            Ok(Self {
                operation,
                condition,
            })
        }
    }
}

fn part1(input: Lines) -> String {
    input
        .map(|line| Instruction::from_str(line).unwrap())
        .fold(2026, |acc, instruction| instruction.run(acc))
        .to_string()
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
    use super::*;
    use advent_of_code::verify;
    use rstest::rstest;

    #[rstest]
    #[case("acc = acc + 48 if acc < 460", Instruction{ operation: Operation::Add(48), condition: Some(Condition::LessThan(460))})]
    #[case("acc = 1538 - acc", Instruction{ operation: Operation::Subtract(1538), condition: None})]
    #[case("acc = 2109 - acc if acc > 1055", Instruction{ operation: Operation::Subtract(2109), condition: Some(Condition::GreaterThan(1055))})]
    #[case("acc = acc + 513", Instruction{ operation: Operation::Add(513), condition: None})]
    fn test_from_str(#[case] input: &str, #[case] expected: Instruction) {
        assert_eq!(
            Instruction::from_str(input),
            Ok(expected),
            "input=\"{input}\""
        );
    }

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "3545");
        verify!(part2, input, "0");
    }
}
