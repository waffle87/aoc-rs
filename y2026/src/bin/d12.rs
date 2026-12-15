// Day 12: Unfathomable Workshop

use std::array::from_fn;

use util::grid::*;
use util::iter::*;
use util::point::*;

type Input = (usize, Vec<Grid<u8>>, Vec<Grid<usize>>);
type Room = [[u64; 4]; 4];

fn parse(input: &str) -> Input {
    let mut to_index = [0; 256];
    let (recursive, mundane): (Vec<_>, Vec<_>) = input
        .split("\n\n\n")
        .enumerate()
        .map(|(i, block)| {
            let [first, second, third] = block.split("\n\n").chunk::<3>().next().unwrap();
            let room = first.as_bytes()[6];
            to_index[room as usize] = i;
            (Grid::parse(second), Grid::parse(third))
        })
        .collect();
    let workshop = to_index['T' as usize];
    let recursive = recursive
        .into_iter()
        .map(
            |Grid {
                 width,
                 height,
                 bytes,
             }| {
                let bytes = bytes.into_iter().map(|b| to_index[b as usize]).collect();
                Grid {
                    width,
                    height,
                    bytes,
                }
            },
        )
        .collect();
    (workshop, mundane, recursive)
}

fn dfs_mundane(grid: &Grid<u8>, cost: &mut [u64; 4], point: Point, from: usize, steps: u64) {
    for to in 0..4 {
        if to != from {
            let next = point + ORTHOGONAL[to];
            if !grid.contains(next) {
                cost[to] = steps;
            } else if grid[next] == b'.' {
                dfs_mundane(grid, cost, next, to ^ 1, steps + 1);
            }
        }
    }
}

fn dfs_recurisve(
    nested: &[Room],
    grid: &Grid<usize>,
    cost: &mut [u64; 4],
    point: Point,
    from: usize,
    steps: u64,
) {
    for to in 0..4 {
        let extra = nested[grid[point]][from][to];
        if to != from && extra != u64::MAX {
            let next = point + ORTHOGONAL[to];
            if grid.contains(next) {
                dfs_recurisve(nested, grid, cost, next, to ^ 1, steps + extra + 1);
            } else {
                cost[to] = steps + extra;
            }
        }
    }
}

fn part1(input: &Input) -> u64 {
    let (workshop, mundane, recursive) = input;
    let size = mundane[*workshop].width;
    let entrances = [
        Point::new(size / 2, 0),
        Point::new(size / 2, size - 1),
        Point::new(0, size / 2),
        Point::new(size - 1, size / 2),
    ];
    let mut nested = vec![Room::default(); recursive.len()];
    let mut expand = nested.clone();

    for depth in 0..9 {
        for room in 0..recursive.len() {
            for (from, &start) in entrances[..3].iter().enumerate() {
                let cost = &mut expand[room][from];
                *cost = [u64::MAX; 4];

                if depth == 0 {
                    dfs_mundane(&mundane[room], cost, start, from, 0);
                } else {
                    dfs_recurisve(&nested, &recursive[room], cost, start, from, 0);
                }
            }
            expand[room][3] = from_fn(|edge| expand[room][edge][3]);
        }
        (nested, expand) = (expand, nested);
    }
    let mut cost = [u64::MAX; 4];
    dfs_recurisve(
        &nested,
        &recursive[*workshop],
        &mut cost,
        entrances[2],
        2,
        0,
    );
    cost[3]
}

fn part2(_input: &Input) -> &'static str {
    "n/a"
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d12.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##

"#;

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 19472200);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), "n/a");
    }
}
