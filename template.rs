fn parse(input: &str) -> &str {
    input
}

fn part1(_input: &str) -> usize {
    todo!()
}

fn part2(_input: &str) -> usize {
    todo!()
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/__DAY__.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 0);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 0);
    }
}
