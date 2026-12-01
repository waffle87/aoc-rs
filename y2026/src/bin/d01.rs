// Day 1: Dusty Shed
use util::hash::*;
use util::parse::*;

type Input = Vec<(u32, u32)>;

fn parse(input: &str) -> Input {
    let mut frequency = FastMap::with_capacity(500);
    input
        .iter_unsigned()
        .for_each(|id| *frequency.entry(id).or_insert(0) += 1);
    let mut pairs: Vec<_> = frequency.into_iter().collect();
    pairs.sort_unstable_by_key(|&(_, count)| count);
    pairs
}

fn part1(input: &Input) -> u32 {
    input.iter().rev().take(3).map(|(id, _)| id).product()
}

fn part2(input: &Input) -> u32 {
    input.iter().take(3).map(|(id, _)| id).product()
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d01.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 193050);
    }
}
