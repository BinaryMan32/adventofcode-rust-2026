use advent_of_code::{Named, Runner, create_runner, named, read_input};
use itertools::Itertools;
use std::{collections::HashMap, str::Lines};

fn part1(input: Lines) -> String {
    input
        .map(|line| line.parse::<u32>().expect("number"))
        .fold(HashMap::<u32, usize>::new(), |mut counts, num| {
            counts
                .entry(num)
                .and_modify(|count| *count += 1)
                .or_insert(1);
            counts
        })
        .into_iter()
        .map(|(num, count)| (count, num))
        .k_largest(3)
        .map(|(_, num)| num)
        .product::<u32>()
        .to_string()
}

fn part2(input: Lines) -> String {
    input
        .map(|line| line.parse::<u32>().expect("number"))
        .fold(HashMap::<u32, usize>::new(), |mut counts, num| {
            counts
                .entry(num)
                .and_modify(|count| *count += 1)
                .or_insert(1);
            counts
        })
        .into_iter()
        .map(|(num, count)| (count, num))
        .k_smallest(3)
        .map(|(_, num)| num)
        .product::<u32>()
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
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "186276");
        verify!(part2, input, "193050");
    }
}
