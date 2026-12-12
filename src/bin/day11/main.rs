use advent_of_code::{Named, Runner, create_runner, named, read_input};
use itertools::Itertools;
use lazy_regex::regex_switch;
use std::{
    collections::BTreeMap,
    fmt::Debug,
    str::{FromStr, Lines},
};

type Number = i64;

#[derive(Clone, Debug, PartialEq)]
struct NumberRange {
    min: Number,
    max: Number,
}

impl NumberRange {
    fn new(min: Number, max: Number) -> Self {
        Self { min, max }
    }

    fn all() -> Self {
        Self::new(-1e15 as i64, 1e15 as i64)
    }

    /**
     * Split a range (min, max) at num
     */
    fn split_at(&self, num: Number) -> (Option<Self>, Option<Self>) {
        if num <= self.min {
            (None, Some(self.clone()))
        } else if num > self.max {
            (Some(self.clone()), None)
        } else {
            (
                Some(Self::new(self.min, num - 1)),
                Some(Self::new(num, self.max)),
            )
        }
    }
}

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

    /// return the ranges on which to run and skip the condition
    fn check_range(&self, acc: &NumberRange) -> (Option<NumberRange>, Option<NumberRange>) {
        match self {
            Condition::LessThan(num) => acc.split_at(*num),
            Condition::GreaterThan(num) => {
                let (skip, run) = acc.split_at(num + 1);
                (run, skip)
            }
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
            Operation::Add(num) => acc.saturating_add(*num),
            Operation::Subtract(num) => num.saturating_sub(acc),
        }
    }

    fn run_range(&self, acc: &NumberRange) -> NumberRange {
        match self {
            Operation::Add(_) => NumberRange::new(self.run(acc.min), self.run(acc.max)),
            Operation::Subtract(_) => NumberRange::new(self.run(acc.max), self.run(acc.min)),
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
struct NumberRangeCount {
    range: NumberRange,
    count: usize,
}

impl NumberRangeCount {
    fn all(count: usize) -> Self {
        let range = NumberRange::all();
        Self { range, count }
    }

    #[cfg(test)]
    fn new(min: Number, max: Number, count: usize) -> Self {
        let range = NumberRange::new(min, max);
        Self { range, count }
    }

    #[cfg(test)]
    fn from_tuples(tuples: &[(Number, Number, usize)]) -> Vec<Self> {
        tuples
            .into_iter()
            .map(|(min, max, count)| Self::new(*min, *max, *count))
            .collect()
    }
}

struct NumberCount {
    changes: BTreeMap<Number, isize>,
}

impl NumberCount {
    fn new() -> Self {
        let changes = BTreeMap::new();
        Self { changes }
    }

    fn ranges(&self) -> Vec<NumberRangeCount> {
        self.changes
            .iter()
            .tuple_windows()
            .scan(0, |total, ((a_num, a_count), (b_num, _))| {
                *total += a_count;
                Some(NumberRangeCount {
                    range: NumberRange {
                        min: *a_num,
                        max: *b_num - 1,
                    },
                    count: *total as usize,
                })
            })
            .collect()
    }

    fn add_change(mut self, number: Number, change: isize) -> Self {
        self.changes
            .entry(number)
            .and_modify(|count| *count += change)
            .or_insert(change);
        self
    }

    fn add_range(self, nrc: NumberRangeCount) -> Self {
        self.add_change(nrc.range.min, nrc.count as isize)
            .add_change(nrc.range.max + 1, -(nrc.count as isize))
    }

    fn count(&self, num: Number) -> usize {
        self.changes
            .range(..=num)
            .map(|(_num, count)| *count)
            .sum::<isize>() as usize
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

    fn run_range(&self, acc: &NumberRange) -> Vec<NumberRange> {
        if let Some(condition) = self.condition.as_ref() {
            let (run, skip) = condition.check_range(acc);
            run.map(|range| self.operation.run_range(&range))
                .into_iter()
                .chain(skip)
                .collect()
        } else {
            vec![self.operation.run_range(acc)]
        }
    }

    fn run_all(&self, numbers: &NumberCount) -> NumberCount {
        numbers
            .ranges()
            .iter()
            .flat_map(|nrc| {
                self.run_range(&nrc.range)
                    .into_iter()
                    .map(|range| NumberRangeCount {
                        range,
                        count: nrc.count,
                    })
            })
            .fold(NumberCount::new(), |nc, range| nc.add_range(range))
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

/**
 * Last 4 instructions in the example, in reverse order:
 *
 * acc = acc + -359
 * 2385: 2026 = 2385 + -359
 *
 * acc = 4769 - acc if acc < 2385
 * input 2385:
 * run 2384: OK: 2385 = 4769 - 2384
 * skip 2385: OK
 *
 * acc = acc + -1 if acc < 2384
 * input 2384:
 * run 2385: NO: 2384 = 2385 + -1
 * skip 2384: OK
 * input 2385:
 * run 2386: NO: 2385 = 2386 + -1
 * skip 2385: OK
 *
 * acc = 4765 - acc if acc < 2382
 * input 2384:
 * run 2381: OK: 2384 = 4765 - 2381
 * skip 2384: OK
 * input 2385:
 * run 2380: OK: 2385 = 4765 - 2380
 * skip 2385: OK
 *
 * There are 89 conditions in my sample input, so the answer could be up to 2^89 if all conditions
 * both run and skip. It's not feasible to check all of the paths, or store the individual numbers.
 *
 * Instead, take the approach of mapping all of the number ranges forwards.
 */
fn part2(input: Lines) -> String {
    input
        .map(|line| Instruction::from_str(line).unwrap())
        .fold(
            NumberCount::new().add_range(NumberRangeCount::all(1)),
            |number_count, instruction| instruction.run_all(&number_count),
        )
        .count(2026)
        .to_string()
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
    #[case("acc = acc + 48 if acc < 460", &[(0, 1000, 1)], &[(48, 459, 1), (460, 507, 2), (508, 1000, 1)])]
    #[case("acc = 1538 - acc", &[(0, 1000, 1)], &[(538, 1538, 1)])]
    #[case("acc = 2109 - acc if acc > 1055", &[(0, 2000, 1)], &[(0, 108, 1), (109, 1053, 2), (1054, 1055, 1)])]
    #[case("acc = acc + 513", &[(0, 1000, 1)], &[(513, 1513, 1)])]
    fn test_run_range(
        #[case] instruction_str: &str,
        #[case] input: &[(Number, Number, usize)],
        #[case] expected: &[(Number, Number, usize)],
    ) {
        let instruction = instruction_str.parse::<Instruction>().unwrap();
        let nc = NumberRangeCount::from_tuples(input)
            .into_iter()
            .fold(NumberCount::new(), |nc, range| nc.add_range(range));
        let expected = NumberRangeCount::from_tuples(expected);
        assert_eq!(
            instruction.run_all(&nc).ranges(),
            expected,
            "instruction={instruction_str}"
        );
    }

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
        verify!(part2, input, "40");
    }
}
