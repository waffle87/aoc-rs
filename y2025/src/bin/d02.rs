// Day 2: Gift Shop
use util::iter::*;
use util::parse::*;

type Range = [u32; 2];
type Pair = [u64; 2];

const FIRST: [Range; 5] = [[2, 1], [4, 2], [6, 3], [8, 4], [10, 5]];
const SECOND: [Range; 6] = [[3, 1], [5, 1], [6, 2], [7, 1], [9, 3], [10, 2]];
const THIRD: [Range; 2] = [[6, 1], [10, 1]];

fn parse(input: &str) -> Vec<Pair> {
    input.iter_unsigned().chunk::<2>().collect()
}

fn sum(ranges: &[Range], input: &[Pair]) -> u64 {
    ranges
        .iter()
        .flat_map(|&[digits, size]| {
            let digits_power = 10_u64.pow(digits);
            let size_power = 10_u64.pow(size);
            let step = (digits_power - 1) / (size_power - 1);
            let start = step * (size_power / 10);
            let end = step * (size_power - 1);

            input.iter().filter_map(move |&[from, to]| {
                let lower = from.next_multiple_of(step).max(start);
                let upper = to.min(end);
                let n = upper.checked_sub(lower)? / step;
                let triangular = n * (n + 1) / 2;
                Some(lower * (n + 1) + step * triangular)
            })
        })
        .sum()
}

fn part1(input: &[Pair]) -> u64 {
    sum(&FIRST, input)
}

fn part2(input: &[Pair]) -> u64 {
    sum(&FIRST, input) + sum(&SECOND, input) - sum(&THIRD, input)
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

    const EXAMPLE: &str = "\
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 1227775554);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 4174379265);
    }
}
