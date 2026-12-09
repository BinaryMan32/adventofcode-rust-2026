use advent_of_code::{Named, Runner, create_runner, named, read_input};
use std::str::Lines;

fn part1(input: Lines) -> String {
    input.take(0).count().to_string()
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

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "0");
        verify!(part2, input, "0");
    }
}
