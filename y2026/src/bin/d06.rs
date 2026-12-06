// Day 6: Obscured Airfield

use util::grid::*;
use util::parse::*;
use util::point::*;

fn parse(input: &str) -> Grid<usize> {
    let mut graph = vec![[0; 4]; 2027];
    let mut edges = vec![0; 2027];

    for line in input.lines() {
        let mut iter = line.iter_unsigned::<usize>();
        let from = iter.next().unwrap();

        for to in iter {
            graph[from][edges[from]] = to;
            edges[from] += 1;
            graph[to][edges[to]] = from;
            edges[to] += 1;
        }
    }
    let size = edges.iter().filter(|&&count| count > 0).count().isqrt() as i32;
    let mut grid = Grid::new(size, size, 0);
    let mut seen = vec![false; 2027];
    let mut light = edges.iter().position(|&count| count == 2).unwrap();
    grid[ORIGIN] = light;
    seen[light] = true;

    for x in 1..size {
        light = *graph[light]
            .iter()
            .find(|&&id| edges[id] <= 3 && !seen[id])
            .unwrap();
        grid[Point::new(x, 0)] = light;
        seen[light] = true;
    }

    for y in 1..size {
        for x in 0..size {
            let point = Point::new(x, y);
            let above = grid[point + UP];
            light = *graph[above].iter().find(|&&id| !seen[id]).unwrap();
            grid[point] = light;
            seen[light] = true;
        }
    }
    grid
}

fn part1(grid: &Grid<usize>) -> usize {
    grid[Point::new(grid.width / 2, grid.height / 2)]
}

fn part2(grid: &Grid<usize>) -> String {
    let [one, two, three] = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];
    let [p, q, r, s] = [1, 2, 3, 2026].map(|id| grid.find(id).unwrap());
    let [t, u, v] = [q, r, s].map(|point| point - p);
    let determinant = t.x * u.y - t.y * u.x;
    let a = u.y * v.x - u.x * v.y;
    let b = t.x * v.y - t.y * v.x;
    let Point { x, y } = (two - one) * a + (three - one) * b;
    format!("{}{}", one.x + x / determinant, one.y + y / determinant)
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d06.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
2026-8
6-9,8
1-4,6
5-2026,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), "47,69");
    }
}
