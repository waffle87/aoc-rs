// Day 4: Printing Department
use util::grid::*;

type Input = (usize, usize);

fn parse(input: &str) -> Input {
    let Grid { width, bytes, .. } = Grid::parse_with_border(input);
    let width = width as usize;
    let center = width + 1;
    let offsets = [
        0,
        1,
        2,
        width,
        width + 2,
        2 * width,
        2 * width + 1,
        2 * width + 2,
    ];
    let mut counts = vec![0; bytes.len()];

    for offset in offsets {
        for (count, &b) in counts[center..].iter_mut().zip(&bytes[offset..]) {
            *count += u8::from(b == b'@');
        }
    }

    for (count, &b) in counts.iter_mut().zip(&bytes) {
        *count = if b == b'@' { *count } else { u8::MAX };
    }

    let mut todo = vec![0; bytes.len()];
    let mut head = 0;
    let mut tail = 0;

    for (index, &count) in counts.iter().enumerate() {
        todo[tail] = index;
        tail += usize::from(count < 4);
    }

    let part_one = tail;

    while head < tail {
        let base = todo[head] - center;
        head += 1;
        for next in offsets.map(|offset| base + offset) {
            let count = counts[next];
            todo[tail] = next;
            tail += usize::from(count == 4);
            counts[next] -= 1
        }
    }
    (part_one, tail)
}

fn part1(input: &Input) -> usize {
    input.0
}

fn part2(input: &Input) -> usize {
    input.1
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

    const EXAMPLE: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 13);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 43);
    }
}
