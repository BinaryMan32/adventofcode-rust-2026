use advent_of_code::{Named, Runner, create_runner, named, read_input};
use std::str::Lines;

fn instructions_of_size(barcode: &str, size: usize) -> Option<String> {
    barcode
        .char_indices()
        .try_fold(vec!['?'; size], |mut pattern, (i, c)| {
            if c != '?' {
                if pattern[i % size] != '?' && pattern[i % size] != c {
                    return None;
                }
                pattern[i % size] = c;
            }
            Some(pattern)
        })
        .map(|v| v.into_iter().collect())
}

fn min_instructions(barcode: &str) -> String {
    (1..=barcode.len())
        .filter_map(|size| instructions_of_size(barcode, size))
        .next()
        .unwrap_or(barcode.to_string())
}

fn part1(input: Lines) -> String {
    input
        .map(|barcode| min_instructions(barcode).len())
        .sum::<usize>()
        .to_string()
}

fn part2(input: Lines) -> String {
    min_instructions(&input.collect::<Vec<_>>().join(""))
        .len()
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

    #[test]
    fn example_part1() {
        assert_eq!(min_instructions("rgbrgbrgbr"), "rgb");
        assert_eq!(min_instructions("?rv"), "vr");
        assert_eq!(min_instructions("o??v???y"), "o?yv?");
        assert_eq!(min_instructions("??bg?v??"), "?vbg");
        assert_eq!(min_instructions("??b?????"), "b");
        assert_eq!(min_instructions("???"), "?");
    }

    #[test]
    fn example_part2() {
        assert_eq!(
            min_instructions(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            "rrovbrgog?yy?vro"
        );
    }
}
