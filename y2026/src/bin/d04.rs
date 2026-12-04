// Day 4: Perilous Pier

fn parse(input: &str) -> &str {
    input
}

fn repeat(barcode: &[u8], size: usize) -> bool {
    (0..size).all(|i| {
        let mut colours = barcode[i..].iter().step_by(size).filter(|&&c| c != b'?');
        colours
            .next()
            .is_none_or(|first| colours.all(|colour| colour == first))
    })
}

fn instructions(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|&size| repeat(barcode, size))
        .unwrap_or(barcode.len())
}

fn part1(input: &str) -> usize {
    input
        .as_bytes()
        .split(|&b| b == b'\n')
        .map(instructions)
        .sum()
}

fn part2(input: &str) -> usize {
    instructions(&input.bytes().filter(|&b| b != b'\n').collect::<Vec<_>>())
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d04.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE1);
        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE2);
        assert_eq!(part2(&input), 16);
    }
}
