// Day 3: Foggy Forest
use util::grid::*;
use util::point::*;
use util::thread::*;

type Input = (u32, u32);
type Iter<'a> = ParIter<'a, Point>;

fn row(grid: &Grid<u8>, indices: &Grid<usize>, trees: &[Point], first: Point, y: i32) -> u32 {
    let from = indices[Point::new(first.x + 1, y)];
    let to = indices[Point::new((first.x + grid.height - y).min(grid.width), y)];

    trees[from..to]
        .iter()
        .map(|&second| {
            let edge = (second - first).clockwise();
            u32::from(grid[first + edge] & grid[second + edge] & 1)
        })
        .sum()
}

fn worker(grid: &Grid<u8>, indices: &Grid<usize>, trees: &[Point], iter: Iter<'_>) -> (u32, u32) {
    let mut aligned = 0;
    let mut rotated = 0;

    for &first in iter {
        aligned += row(grid, indices, trees, first, first.y);
        for y in first.y + 1..(first.y + 1 + first.x).min(grid.height) {
            rotated += row(grid, indices, trees, first, y);
        }
    }
    (aligned, rotated)
}

fn parse(input: &str) -> Input {
    let grid = Grid::parse(input);
    let mut indices = Grid::new(grid.width + 1, grid.height, 0);
    let mut trees = Vec::with_capacity(2_000);

    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);
            indices[point] = trees.len();
            if grid[point] == b'#' {
                trees.push(point);
            }
        }
        indices[Point::new(grid.width, y)] = trees.len();
    }

    let res = spawn_parallel_iterator(&trees, |iter| worker(&grid, &indices, &trees, iter));
    res.iter().fold((0, 0), |(part_one, part_two), (a, r)| {
        (part_one + a, part_two + a + r)
    })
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
