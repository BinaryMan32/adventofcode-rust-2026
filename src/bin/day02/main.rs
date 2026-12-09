use advent_of_code::{Named, Runner, create_runner, named, read_input};
use itertools::Itertools;
use std::{iter::once, str::Lines};

const PATTERN: &str = "roygbv";

fn parse_program(mut input: Lines) -> Vec<usize> {
    input
        .next()
        .expect("first line")
        .chars()
        .map(|c| PATTERN.find(c).expect("valid color"))
        .collect_vec()
}

fn distance(from: usize, to: usize) -> usize {
    if from == to {
        PATTERN.len()
    } else {
        (to + PATTERN.len() - from) % PATTERN.len()
    }
}

fn part1(input: Lines) -> String {
    let program = once(0).chain(parse_program(input)).collect_vec();
    program
        .into_iter()
        .tuple_windows()
        .map(|(a, b)| distance(a, b))
        .sum::<usize>()
        .to_string()
}

/**
 * Rearrange the colors in the input program to produce the longest possible program.
 * Observations:
 * - duplicates should be consecutive since all duplicates of any color add the pattern length
 * - red first is best since the robot starts at red
 * - furthest distance is the color before, so try other colors in descending order
 */
fn part2(input: Lines) -> String {
    let program_counts = parse_program(input).into_iter().counts();
    let colors = once(0)
        .chain((1..PATTERN.len()).rev())
        .filter_map(|c| program_counts.get(&c).map(|&count| (c, count)));
    once((0, 0))
        .chain(colors)
        .tuple_windows()
        .map(|((from, _), (to, count))| distance(from, to) + (count - 1) * PATTERN.len())
        .sum::<usize>()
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

    #[test]
    fn part1_example1() {
        let input = "obbvb";
        verify!(part1, input, "16");
    }

    #[test]
    fn part1_example2() {
        let input = "roygbv";
        verify!(part1, input, "11");
    }

    #[test]
    fn part1_example3() {
        let input = "vbgyor";
        verify!(part1, input, "30");
    }

    #[test]
    fn part1_example4() {
        let input = "vvvvvv";
        verify!(part1, input, "35");
    }

    #[test]
    fn part2_example1() {
        let input = "rybryb";
        verify!(part2, input, "32");
    }

    #[test]
    fn part2_example2() {
        let input = "vrvbvg";
        verify!(part2, input, "33");
    }

    #[test]
    fn part2_example3() {
        let input = "groovyyoyo";
        verify!(part2, input, "55");
    }

    #[test]
    fn part2_example4() {
        let input = "roygbvroygbvroygbv";
        verify!(part2, input, "103");
    }
}
