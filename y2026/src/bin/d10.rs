// Day 10: Icy Expanse

use std::array::from_fn;
use std::collections::VecDeque;
use util::grid::*;
use util::hash::*;
use util::point::*;

const ROBOTS: usize = 12;
const BUCKETS: usize = 32;

type Input = Vec<(Vec<Point>, Vec<Point>, Grid<usize>)>;

fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .map(|chunk| {
            let grid = Grid::parse(chunk);
            let mut todo = VecDeque::new();
            let mut cost = grid.same_size_with(usize::MAX);
            let find = |needle: u8| {
                grid.points()
                    .filter(|&point| grid[point] == needle)
                    .collect()
            };
            let starts: Vec<_> = find(b'@');
            let ends: Vec<_> = find(b'S');

            for &end in &ends {
                todo.push_back((end, 0));
                cost[end] = 0;
            }

            while let Some((point, steps)) = todo.pop_front() {
                for next in ORTHOGONAL.map(|o| point + o) {
                    if grid[next] != b'#' && cost[next] == usize::MAX {
                        todo.push_back((next, steps + 1));
                        cost[next] = steps + 1;
                    }
                }
            }
            (starts, ends, cost)
        })
        .collect()
}

fn astar(starts: &[Point], ends: &[Point], cost: &Grid<usize>) -> usize {
    let to_index = |point: Point| (cost.width * point.y + point.x) as u16;
    let mut up = vec![0; cost.bytes.len()];
    let mut down = vec![0; cost.bytes.len()];
    let mut left = vec![0; cost.bytes.len()];
    let mut right = vec![0; cost.bytes.len()];

    for point in cost.points() {
        if cost[point] < usize::MAX {
            let from = to_index(point);

            for (direction, array) in [
                (UP, &mut up),
                (DOWN, &mut down),
                (LEFT, &mut left),
                (RIGHT, &mut right),
            ] {
                let next = point + direction;
                array[from as usize] = if cost[next] < usize::MAX {
                    to_index(next)
                } else {
                    from
                };
            }
        }
    }

    let size = starts.len();
    let mut points = [0; ROBOTS];
    let mut finish = [0; ROBOTS];

    for i in 0..size {
        points[i] = to_index(starts[i]);
        finish[i] = to_index(ends[i]);
    }

    let mut i = 0;
    let mut todo: [_; BUCKETS] = from_fn(|_| Vec::with_capacity(1_000));
    let mut best = FastMap::new();

    todo[0].push((points, 0));
    best.insert(points, 0);

    loop {
        while let Some((points, steps)) = todo[i % BUCKETS].pop() {
            if points == finish {
                return steps;
            }
            if steps > best[&points] {
                continue;
            }

            for array in [&up, &down, &left, &right] {
                let next = points.map(|point| array[point as usize]);
                let next_steps = steps + 1;
                let heuristic = next[..size]
                    .iter()
                    .map(|&point| cost.bytes[point as usize])
                    .max()
                    .unwrap();

                if best.get(&next).is_none_or(|&c| next_steps < c) {
                    todo[(heuristic + next_steps) % BUCKETS].push((next, next_steps));
                    best.insert(next, next_steps);
                }
            }
        }
        i += 1;
    }
}

fn part1(input: &Input) -> usize {
    input
        .iter()
        .map(|(starts, _, cost)| starts.iter().map(|&start| cost[start]).sum::<usize>())
        .product()
}

fn part2(input: &Input) -> usize {
    input
        .iter()
        .map(|(starts, ends, cost)| astar(starts, ends, cost))
        .product()
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d10.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 48384);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), 11424);
    }
}
