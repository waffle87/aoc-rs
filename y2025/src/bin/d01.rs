// Day 1: Secret Entrance
use util::parse::*;

type Input = (i32, i32);

fn parse(input: &str) -> Input {
    let directions = input.bytes().filter(u8::is_ascii_uppercase);
    let amounts = input.iter_signed::<i32>();

    let (_, part_one, part_two) = directions.zip(amounts).fold(
        (50, 0, 0),
        |(dial, part_one, part_two), (direction, amount)| {
            let (dial, zeros) = if direction == b'R' {
                let total = dial + amount;
                (total % 100, total / 100)
            } else {
                let reversed = (100 - dial) % 100;
                ((dial - amount).rem_euclid(100), (reversed + amount) / 100)
            };
            (dial, part_one + i32::from(dial == 0), part_two + zeros)
        },
    );
    (part_one, part_two)
}

fn part1(input: &Input) -> i32 {
    input.0
}

fn part2(input: &Input) -> i32 {
    input.1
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
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 3);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 6);
    }
}
