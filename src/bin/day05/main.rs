use advent_of_code::{Named, Runner, create_runner, named, read_input};
use lazy_regex::{regex_captures, regex_switch};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::{FromStr, Lines},
};

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, button) = regex_captures!(r"^\[([^\]]+)\]$", s).ok_or(())?;
        regex_switch!(button,
            r"^(?<num>\d+)$" => Button::Append(num.to_string()),
            r"^\*(?<num>\d+)$" => Button::Multiply(num.parse().unwrap()),
            r"^/(?<num>\d+)$" => Button::Divide(num.parse().unwrap()),
            r"^(?<from>\d)->(?<to>\d)$" => Button::Replace(from.chars().next().unwrap(), to.chars().next().unwrap()),
            r"^oct$" => Button::Octal,
            r"^bksp$" => Button::Backspace,
        ).ok_or(())
    }
}

impl Button {
    fn parse_line(line: &str) -> Vec<Self> {
        line.split_whitespace()
            .map(|s| s.parse().expect("valid button"))
            .collect()
    }

    fn apply(&self, display: u32) -> u32 {
        match self {
            Button::Append(s) => if display > 0 {
                format!("{}{}", display, s)
            } else {
                s.to_owned()
            }
            .parse()
            .unwrap(),
            Button::Multiply(n) => display * n,
            Button::Divide(n) => display / n,
            Button::Replace(from, to) => display
                .to_string()
                .replace(*from, &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", display).parse().unwrap(),
            Button::Backspace => display / 10,
        }
    }
}

struct State {
    display: u32,
    presses: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            display: 0,
            presses: 3,
        }
    }
}

fn part1(mut input: Lines) -> String {
    let buttons = Button::parse_line(input.next().expect("first line"));
    let mut traverse = VecDeque::from([State::default()]);
    let mut visited = HashMap::new();
    while let Some(state) = traverse.pop_front() {
        for button in &buttons {
            let new_state = State {
                display: button.apply(state.display),
                presses: state.presses - 1,
            };
            if new_state.presses < *visited.get(&new_state.display).unwrap_or(&usize::MAX) {
                visited.insert(new_state.display, new_state.presses);
                if new_state.presses > 0 {
                    traverse.push_back(new_state);
                }
            }
        }
    }
    visited.keys().sum::<u32>().to_string()
}

fn part2(mut input: Lines) -> String {
    let buttons = Button::parse_line(input.next().expect("first line"));
    let mut traverse = VecDeque::from([0]);
    let mut visited = HashSet::new();
    while let Some(display) = traverse.pop_front() {
        for button in &buttons {
            let new_display = button.apply(display);
            if new_display < 10000 && visited.insert(new_display) {
                traverse.push_back(new_display);
            }
        }
    }
    visited.into_iter().sum::<u32>().to_string()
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
    #[case("[9]", Button::Append("9".to_string()))]
    #[case("[*9]", Button::Multiply(9))]
    #[case("[/2]", Button::Divide(2))]
    #[case("[1->9]", Button::Replace('1', '9'))]
    #[case("[oct]", Button::Octal)]
    #[case("[bksp]", Button::Backspace)]
    fn test_button_from_string(#[case] input: &str, #[case] expected: Button) {
        assert_eq!(input.parse::<Button>().unwrap(), expected);
    }

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "4268");
        verify!(part2, input, "35332647");
    }
}
