use advent_of_code::{Named, Runner, create_runner, named, read_input};
use lazy_regex::regex_captures;
use std::str::Lines;

struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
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

fn get_password(input: &Input) -> String {
    let password_start = input.password_start - 1;
    let password_end = password_start + input.password_length;
    let mut password = input.seed.clone();
    for n in 0.. {
        if password.len() >= password_end {
            break;
        }
        password = password
            .chars()
            .chain(password[n..(n + n + 1)].chars().rev())
            .collect()
    }
    password[password_start..password_end].to_string()
}

fn part1(input: Lines) -> String {
    let input = parse_input(input);
    get_password(&input)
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
        verify!(part1, input, "dceacbed");
        verify!(part2, input, "0");
    }
}
