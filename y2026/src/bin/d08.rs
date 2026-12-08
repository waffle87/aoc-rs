// Day 8: Word Pass

use util::parse::*;

type Input = (Vec<char>, usize, usize);

fn parse(input: &str) -> Input {
    let tokens: Vec<_> = input.split_ascii_whitespace().collect();
    let seed = tokens[1].chars().collect();
    let start = tokens[4].unsigned();
    let length = tokens[7].unsigned();
    (seed, start, length)
}

fn password(input: &Input, offset: usize) -> String {
    let (seed, start, length) = input;
    let from = start + offset - 1;
    let to = from + length;
    (from..to).map(|i| letter(seed, i)).collect()
}

fn letter(seed: &[char], mut i: usize) -> char {
    let size = seed.len();
    while i >= size {
        i -= size;
        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;
        i = 2 * (n - 1) - (i - sum);
    }
    seed[i]
}

fn part1(input: &Input) -> String {
    password(input, 0)
}

fn part2(input: &Input) -> String {
    password(input, 100_000_000_000_000)
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d08.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), "edebcaac");
    }
}
