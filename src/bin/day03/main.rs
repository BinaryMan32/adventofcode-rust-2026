use advent_of_code::{Named, Runner, create_runner, named, read_input};
use itertools::Itertools;
use std::str::Lines;

struct TreeMap {
    cells: Vec<Vec<bool>>,
}

impl TreeMap {
    fn parse(input: Lines) -> Self {
        let cells = input
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '.' => false,
                        '#' => true,
                        _ => panic!("invalid character"),
                    })
                    .collect_vec()
            })
            .collect_vec();
        assert_eq!(cells.len(), cells[0].len());
        assert_eq!(cells.iter().map(|row| row.len()).unique().count(), 1);
        Self { cells }
    }

    fn size(&self) -> usize {
        self.cells.len()
    }

    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.cells[y][x % self.size()]
    }

    fn num_squares_of_size(&self, size: usize) -> usize {
        (0..(self.size() - size))
            .map(|y| {
                (0..(self.size() - size))
                    .filter(|x| {
                        [(0, 0), (size, 0), (0, size), (size, size)]
                            .into_iter()
                            .all(|(dx, dy)| self.is_tree(x + dx, y + dy))
                    })
                    .count()
            })
            .sum()
    }

    fn num_squares(&self) -> usize {
        (2..self.size())
            .map(|size| self.num_squares_of_size(size))
            .sum()
    }

    fn num_squares_of_size_rotated(&self, size: usize) -> usize {
        (0..(self.size() - size))
            .map(|y| {
                (0..(self.size() - size))
                    .map(|x| {
                        (0..size)
                            .filter(|&rot| {
                                [(rot, 0), (size, rot), (0, size - rot), (size - rot, size)]
                                    .into_iter()
                                    .all(|(dx, dy)| self.is_tree(x + dx, y + dy))
                            })
                            .count()
                    })
                    .sum::<usize>()
            })
            .sum()
    }

    fn num_squares_rotated(&self) -> usize {
        (2..self.size())
            .map(|size| self.num_squares_of_size_rotated(size))
            .sum()
    }
}

fn part1(input: Lines) -> String {
    TreeMap::parse(input).num_squares().to_string()
}

fn part2(input: Lines) -> String {
    TreeMap::parse(input).num_squares_rotated().to_string()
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
        verify!(part1, input, "5");
        verify!(part2, input, "6");
    }
}
