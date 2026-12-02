use advent_of_code::{Named, Runner, create_runner, named};
use itertools::Itertools;
use std::{iter::once, str::Lines};

fn part1(mut input: Lines) -> String {
    let pattern = "roygbv";
    let program = once(0)
        .chain(
            input
                .next()
                .expect("first line")
                .chars()
                .map(|c| pattern.find(c).expect("valid color")),
        )
        .collect_vec();
    program
        .into_iter()
        .tuple_windows()
        .map(|(a, b)| {
            if a == b {
                pattern.len()
            } else {
                (b + pattern.len() - a) % pattern.len()
            }
        })
        .sum::<usize>()
        .to_string()
}

fn part2(input: Lines) -> String {
    input.take(0).count().to_string()
}

fn main() {
    let input = include_str!("input.txt");
    let runner: &Runner = create_runner!();
    runner.run(named!(part1), input);
    runner.run(named!(part2), input);
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::verify;

    #[test]
    fn example1() {
        let input = "obbvb";
        verify!(part1, input, "16");
        verify!(part2, input, "0");
    }

    #[test]
    fn example2() {
        let input = "roygbv";
        verify!(part1, input, "11");
        verify!(part2, input, "0");
    }

    #[test]
    fn example3() {
        let input = "vbgyor";
        verify!(part1, input, "30");
        verify!(part2, input, "0");
    }

    #[test]
    fn example4() {
        let input = "vvvvvv";
        verify!(part1, input, "35");
        verify!(part2, input, "0");
    }
}
