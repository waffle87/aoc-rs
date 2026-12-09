// Day 7: Lava Flows

use std::array::from_fn;
use util::bitset::*;
use util::hash::*;
use util::math::*;
use util::parse::*;

const T: usize = 0;
const U: usize = 0;
const SHOVEL: usize = 2;
const X: usize = 3;

type Input = (String, String);

#[derive(Clone, Copy, Default)]
struct Bitset {
    bits: [u64; 16],
}

impl Bitset {
    fn set(&mut self, offset: usize, bit: bool) {
        let mask = 1 << (offset % 64);
        let word = &mut self.bits[offset / 64];
        if bit { *word |= mask } else { *word &= !mask }
    }

    fn union(self, other: Self) -> Self {
        Self {
            bits: from_fn(|i| self.bits[i] | other.bits[i]),
        }
    }

    fn biterator(self) -> impl Iterator<Item = usize> {
        self.bits
            .into_iter()
            .enumerate()
            .flat_map(|(i, a)| a.biterator().map(move |j| i * 64 + j))
    }
}

fn parse(input: &str) -> Input {
    let mut indices = FastMap::with_capacity(1_000);
    indices.extend([("t", T), ("u", U), ("SHOVEL", SHOVEL), ("X", X)]);
    let mut index = |id| {
        let size = indices.len();
        *indices.entry(id).or_insert(size)
    };
    let mut tokens = Vec::new();
    let compact: Vec<_> = input
        .lines()
        .map(|line| {
            tokens.clear();
            tokens.extend(line.split([' ', ',']));

            match tokens[..] {
                [x, "is", "at", t, u] => [
                    (T, t.signed()),
                    (U, u.signed()),
                    (index(x), 1),
                    (index(x), 1),
                ],
                [y, "is", t, u, "from", x] => [
                    (T, t.signed()),
                    (U, u.signed()),
                    (index(x), -1),
                    (index(y), 1),
                ],
                [z, "is", "between", x, "and", y] => {
                    [(index(x), -1), (index(y), -1), (index(z), 2), (index(z), 2)]
                }
                _ => unreachable!(),
            }
        })
        .collect();

    let width = indices.len();
    let height = compact.len();
    let mut cols_to_rows = vec![Bitset::default(); width];
    let mut rows_to_cols = vec![Bitset::default(); height];
    let mut equations = vec![vec![0; width]; height];

    for (row, terms) in compact.into_iter().enumerate() {
        for (col, value) in terms {
            cols_to_rows[col].set(row, true);
            rows_to_cols[row].set(col, true);
            equations[row][col] = value;
        }
    }

    let mut todo = vec![true; height];
    let mut shovel_row = height;
    let mut x_row = height;

    for pivot_col in 2..width {
        let Some(pivot_row) = cols_to_rows[pivot_col].biterator().find(|&row| todo[row]) else {
            continue;
        };
        todo[pivot_row] = false;

        for row in cols_to_rows[pivot_col]
            .biterator()
            .filter(|&row| todo[row] || row == shovel_row || row == x_row)
        {
            let pivot = equations[pivot_row][pivot_col];
            let other = equations[row][pivot_col];
            let gcd = other.gcd(pivot);
            let (first, second) = (pivot / gcd, other / gcd);

            for col in rows_to_cols[pivot_row].union(rows_to_cols[row]).biterator() {
                let value = first * equations[row][col] - second * equations[pivot_row][col];
                equations[row][col] = value;
                cols_to_rows[col].set(row, value != 0);
                rows_to_cols[row].set(col, value != 0);
            }
        }
        match pivot_col {
            SHOVEL => shovel_row = pivot_row,
            X => x_row = pivot_row,
            _ => (),
        }
    }

    let solve = |row: usize, col: usize| {
        let equation = &equations[row];
        format!(
            "{},{}",
            equation[T] / equation[col],
            equation[U] / equation[col]
        )
    };

    (solve(shovel_row, SHOVEL), solve(x_row, X))
}

fn part1(input: &Input) -> &str {
    &input.0
}

fn part2(input: &Input) -> &str {
    &input.1
}

fn main() {
    let raw = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/d07.txt"))
        .expect("failed to read input file");

    let input = parse(&raw);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is -10378,-13261 from D
";

    #[test]
    fn test_part1() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), "10185,13797");
    }

    #[test]
    fn test_part2() {
        let input = parse(EXAMPLE);
        assert_eq!(part2(&input), "123,456");
    }
}
