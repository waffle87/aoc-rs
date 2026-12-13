// Day 11: Sprawling Warehouse
use util::parse::*;

#[derive(Clone, Copy)]
enum Instruction {
    Add(i64),
    AddLessThan(i64, i64),
    AddGreaterThan(i64, i64),
    Sub(i64),
    SubLessThan(i64, i64),
    SubGreaterThan(i64, i64),
}

fn parse(input: &str) -> Vec<Instruction> {
    let mut tokens = Vec::new();
    input
        .lines()
        .map(|line| {
            tokens.clear();
            tokens.extend(line.split_ascii_whitespace());
            match tokens[2..] {
                [_, "+", x] => Instruction::Add(x.signed()),
                [_, "+", x, .., "<", y] => Instruction::AddLessThan(x.signed(), y.signed()),
                [_, "+", x, .., ">", y] => Instruction::AddGreaterThan(x.signed(), y.signed()),
                [x, "-", _] => Instruction::Sub(x.signed()),
                [x, "-", .., "<", y] => Instruction::SubLessThan(x.signed(), y.signed()),
                [x, "-", .., ">", y] => Instruction::SubGreaterThan(x.signed(), y.signed()),
                _ => unreachable!(),
            }
        })
        .collect()
}

fn prefix_sum(deltas: &[(i64, i64)], target: i64) -> i64 {
    deltas
        .iter()
        .filter_map(|&(k, v)| (k <= target).then_some(v))
        .sum()
}

fn part1(input: &[Instruction]) -> i64 {
    input
        .iter()
        .fold(2026, |acc, &instruction| match instruction {
            Instruction::Add(x) => acc + x,
            Instruction::AddLessThan(x, y) if acc < y => acc + x,
            Instruction::AddGreaterThan(x, y) if acc > y => acc + x,
            Instruction::Sub(x) => x - acc,
            Instruction::SubLessThan(x, y) if acc < y => x - acc,
            Instruction::SubGreaterThan(x, y) if acc > y => x - acc,
            _ => acc,
        })
}

fn part2(input: &[Instruction]) -> i64 {
    let min = i64::MIN;
    let max = i64::MAX;
    let infinity = 1 << 62;
    let mut deltas = vec![(-infinity, 1), (infinity, -1)];
    for &instruction in input {
        let (x, add, sub, new) = match instruction {
            Instruction::Add(x) => (x, min..max, 0..0, vec![]),
            Instruction::AddLessThan(x, y) => {
                let sum = prefix_sum(&deltas, y - 1);
                (x, min..y, 0..0, vec![(y, sum), (y + x, -sum)])
            }
            Instruction::AddGreaterThan(x, y) => {
                let sum = prefix_sum(&deltas, y);
                (x, y + 1..max, 0..0, vec![(y + 1, -sum), (y + 1 + x, sum)])
            }
            Instruction::Sub(x) => (x, 0..0, min..max, vec![]),
            Instruction::SubLessThan(x, y) => {
                let sum = prefix_sum(&deltas, y - 1);
                (x, 0..0, min..y, vec![(y, sum), (x - y + 1, sum)])
            }
            Instruction::SubGreaterThan(x, y) => {
                let sum = prefix_sum(&deltas, y);
                (x, 0..0, y + 1..max, vec![(y + 1, -sum), (x - y, -sum)])
            }
        };
        for (k, v) in &mut deltas {
            if add.contains(k) {
                *k += x;
            } else if sub.contains(k) {
                *k = x + 1 - *k;
                *v = -*v;
            }
        }
        deltas.extend(new);
    }
    prefix_sum(&deltas, 2026)
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d11.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 3545);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 40);
    }
}
