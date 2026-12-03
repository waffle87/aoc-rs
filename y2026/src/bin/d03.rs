// Day 3: Foggy Forest
use util::grid::*;

type Input = (u32, u32);

fn parse(input: &str) -> Input {
    let grid = Grid::parse(input);
    let tree = |point| grid.contains(point) && grid[point] == b'#';
    let trees: Vec<_> = grid.points().filter(|&point| grid[point] == b'#').collect();

    let mut part_one = 0;
    let mut part_two = 0;

    for (i, &first) in trees.iter().enumerate() {
        for &second in &trees[i + 1..] {
            if first.x < second.x {
                let orthogonal = (second - first).clockwise();
                let square = tree(first + orthogonal) && tree(second + orthogonal);
                part_one += u32::from(square && first.y == second.y);
                part_two += u32::from(square);
            }
        }
    }
    (part_one, part_two)
}

fn part1(input: &Input) -> u32 {
    input.0
}

fn part2(input: &Input) -> u32 {
    input.1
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

    const EXAMPLE1: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const EXAMPLE2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE1);
        assert_eq!(part1(&input), 2);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE2);
        assert_eq!(part2(&input), 6);
    }
}
