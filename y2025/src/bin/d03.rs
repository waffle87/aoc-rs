// Day 3: Lobby
use util::parse::*;

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn solve<const N: usize>(input: &[&str]) -> u64 {
    let mut batteries = [0; N];
    input
        .iter()
        .map(|&bank| {
            let (head, tail) = bank.split_at(bank.len() - N);
            batteries.copy_from_slice(tail.as_bytes());
            for mut next in head.bytes().rev() {
                for battery in &mut batteries {
                    if next < *battery {
                        break;
                    }
                    (*battery, next) = (next, *battery);
                }
            }
            batteries
                .iter()
                .fold(0, |joltage, &b| 10 * joltage + b.to_decimal::<u64>())
        })
        .sum()
}

fn part1(input: &[&str]) -> u64 {
    solve::<2>(input)
}

fn part2(input: &[&str]) -> u64 {
    solve::<12>(input)
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d03.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
987654321111111
811111111111119
234234234234278
818181911112111
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 357);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 3121910778619);
    }
}
