// Day 2: Fulminating Farmland

use std::iter::once;

#[inline]
fn to_index(b: u8) -> usize {
    match b {
        b'r' => 6,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn parse(input: &str) -> Vec<usize> {
    once(6).chain(input.trim().bytes().map(to_index)).collect()
}

fn part1(input: &[usize]) -> usize {
    input
        .array_windows()
        .map(|&[from, to]| if to > from { to - from } else { 6 + to - from })
        .sum()
}

fn part2(input: &[usize]) -> usize {
    let furthest = input.iter().map(|&n| 6 - n).max().unwrap();
    6 * (input.len() - 1) - furthest
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d02.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for (program, expected) in cases {
            assert_eq!(part1(&parse(program)), expected);
        }
    }

    #[test]
    fn test_part2() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (program, expected) in cases {
            assert_eq!(part2(&parse(program)), expected);
        }
    }
}
