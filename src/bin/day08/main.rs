use advent_of_code::{Named, Runner, create_runner, named, read_input};
use lazy_regex::regex_captures;
use std::{ops::Range, str::Lines};

struct Input {
    seed: String,
    /// password_start is 1 based, prefer using password_range()
    password_start: usize,
    password_length: usize,
}

impl Input {
    fn password_range(&self) -> Range<usize> {
        let password_start = self.password_start - 1;
        password_start..(password_start + self.password_length)
    }

    fn with_password_start_offset(self, offset: usize) -> Self {
        let password_start = self.password_start + offset;
        Self {
            password_start,
            ..self
        }
    }
}

fn parse_input(mut input: Lines) -> Input {
    let seed = regex_captures!(r"^Seed: ([a-z]+)$", input.next().expect("line 1"))
        .expect("match")
        .1
        .to_string();
    let password_start =
        regex_captures!(r"^Password start: ([0-9]+)$", input.next().expect("line 2"))
            .expect("match")
            .1
            .parse()
            .expect("number");
    let password_length = regex_captures!(
        r"^Password length: ([0-9]+)$",
        input.next().expect("line 3")
    )
    .expect("match")
    .1
    .parse()
    .expect("number");
    Input {
        seed,
        password_start,
        password_length,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Step {
    number: usize,
    output_range: Range<usize>,
}

impl Step {
    fn new(seed_length: usize, number: usize) -> Self {
        let start = seed_length + number * number.saturating_sub(1) / 2;
        let output_range = start..(start + number);
        Self {
            number,
            output_range,
        }
    }

    fn from_offset(seed_length: usize, offset: usize) -> Option<Step> {
        // solve "start" from new() from number by rewriting in terms of a * x^2 + b * x + c = 0
        // start = seed_length + (number-1) * (number) / 2
        // (number-1) * (number) / 2 + (seed_length - start) = 0
        // (number^2 - number) / 2 + (seed_length - start) = 0
        // 0.5 * number^2 - 0.5 * number + (seed_length - start) = 0
        // now use the quadratic formula to find the solution
        let a = 0.5;
        let b = -0.5;
        let c = seed_length as f64 - offset as f64;
        let discriminant = b * b - 4.0 * a * c;
        if discriminant >= 0.0 {
            // ignore the second solution at -sqrt since it will never be positive
            let number = ((-b + discriminant.sqrt()) / (2.0 * a)).floor() as usize;
            Some(Self::new(seed_length, number))
        } else {
            None
        }
    }

    fn input_range(&self) -> Range<usize> {
        let start = self.number.saturating_sub(1);
        start..(start + self.number)
    }

    fn to_input_offset(&self, output_offset: usize) -> Option<usize> {
        let input_range = self.input_range();
        output_offset
            .checked_sub(self.output_range.start)
            .and_then(|index| input_range.end.checked_sub(index + 1))
            .filter(|&index| index >= input_range.start)
    }
}

fn get_password_char(input: &Input, index: usize) -> char {
    if let Some(character) = input.seed.chars().nth(index) {
        character
    } else {
        let index = Step::from_offset(input.seed.len(), index)
            .map(|step| step.to_input_offset(index).expect("offset in range"))
            .expect("valid step");
        get_password_char(input, index)
    }
}

fn get_password(input: &Input) -> String {
    String::from_iter(
        input
            .password_range()
            .map(|index| get_password_char(input, index)),
    )
}

fn part1(input: Lines) -> String {
    let input = parse_input(input);
    get_password(&input)
}

const PASSWORD_START_OFFSET: usize = 100000000000000;

/**
 * Adds PASSWORD_START_OFFSET to input.password_start
 *
 * This number is about 91 TiB, and requires 47 bits to store the offset.
 */
fn part2(input: Lines) -> String {
    let input = parse_input(input).with_password_start_offset(PASSWORD_START_OFFSET);
    get_password(&input)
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
    #[case(0, Step{ number: 0, output_range: 5..5 })]
    #[case(1, Step{ number: 1, output_range: 5..6 })]
    #[case(2, Step{ number: 2, output_range: 6..8 })]
    #[case(3, Step{ number: 3, output_range: 8..11 })]
    #[case(4, Step{ number: 4, output_range: 11..15 })]
    #[case(5, Step{ number: 5, output_range: 15..20 })]
    fn test_step_new(#[case] number: usize, #[case] expected: Step) {
        let seed_length = 5;
        assert_eq!(Step::new(seed_length, number), expected, "number={number}")
    }

    #[rstest]
    #[case(0, 0..0)]
    #[case(1, 0..1)]
    #[case(2, 1..3)]
    #[case(3, 2..5)]
    #[case(4, 3..7)]
    #[case(5, 4..9)]
    fn test_step_input_range(#[case] number: usize, #[case] expected: Range<usize>) {
        let seed_length = 5;
        assert_eq!(
            Step::new(seed_length, number).input_range(),
            expected,
            "number={number}"
        )
    }

    #[rstest]
    #[case(1, 4, None)]
    #[case(1, 5, Some(0))]
    #[case(1, 6, None)]
    #[case(2, 5, None)]
    #[case(2, 6, Some(2))]
    #[case(2, 7, Some(1))]
    #[case(2, 8, None)]
    #[case(3, 7, None)]
    #[case(3, 8, Some(4))]
    #[case(3, 9, Some(3))]
    #[case(3, 10, Some(2))]
    #[case(3, 11, None)]
    fn test_step_to_input_offset(
        #[case] number: usize,
        #[case] output_offset: usize,
        #[case] input_offset: Option<usize>,
    ) {
        let seed_length = 5;
        assert_eq!(
            Step::new(seed_length, number).to_input_offset(output_offset),
            input_offset,
            "number={number} output_offset={output_offset}"
        )
    }

    #[rstest]
    #[case(5, 1)]
    #[case(6, 2)]
    #[case(7, 2)]
    #[case(8, 3)]
    #[case(9, 3)]
    #[case(10, 3)]
    #[case(11, 4)]
    #[case(12, 4)]
    fn test_step_from_offset(#[case] offset: usize, #[case] number: usize) {
        let seed_length = 5;
        assert_eq!(
            Step::from_offset(seed_length, offset),
            Some(Step::new(seed_length, number)),
            "offset={offset} number={number}"
        )
    }

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "dceacbed");
        verify!(part2, input, "edebcaac");
    }
}
