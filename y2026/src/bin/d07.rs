// Day 7: Lava Flows

use std::mem::take;
use util::hash::*;
use util::math::*;
use util::parse::ParseExt;

type Input = (String, String);

const T: &str = "t";
const U: &str = "u";

fn parse(input: &str) -> Input {
    let mut tokens = Vec::new();
    let mut rows = Vec::new();
    let mut columns = FastMap::new();

    for (i, line) in input.lines().enumerate() {
        tokens.clear();
        tokens.extend(line.split([' ', ',']));
        match tokens[..] {
            [x, "is", "at", t, u] => {
                rows.push(FastMap::build([(x, 1), (T, t.signed()), (U, u.signed())]));
                columns.entry(x).or_insert_with(Vec::new).push(i);
            }
            [y, "is", t, u, "from", x] => {
                rows.push(FastMap::build([
                    (y, 1),
                    (T, t.signed()),
                    (U, u.signed()),
                    (x, -1),
                ]));
                columns.entry(y).or_insert_with(Vec::new).push(i);
                columns.entry(x).or_insert_with(Vec::new).push(i);
            }
            [z, "is", "between", x, "and", y] => {
                rows.push(FastMap::build([(z, 2), (x, -1), (y, -1)]));
                columns.entry(z).or_insert_with(Vec::new).push(i);
                columns.entry(x).or_insert_with(Vec::new).push(i);
                columns.entry(y).or_insert_with(Vec::new).push(i);
            }
            _ => unreachable!(),
        }
    }

    let ids: Vec<_> = columns.keys().copied().collect();
    let mut used = vec![false; rows.len()];

    for id in ids {
        let mut targets = columns.remove(id).unwrap();
        let found = targets
            .iter()
            .position(|&to| !used[to] && rows[to].contains_key(id));
        let Some(index) = found else {
            columns.insert(id, targets);
            continue;
        };

        targets.swap(0, index);
        let from = targets[0];
        used[from] = true;
        let equation = take(&mut rows[from]);
        let pivot: i32 = equation[id];

        for to in targets.drain(1..) {
            let other = &mut rows[to];
            let Some(&coefficient) = other.get(id) else {
                continue;
            };
            other.values_mut().for_each(|v| *v *= pivot);

            for (&column, &this) in &equation {
                let entry = other.entry(column).or_insert_with(|| {
                    if let Some(list) = columns.get_mut(column) {
                        list.push(to);
                    }
                    0
                });
                *entry -= coefficient * this;
            }
            other.retain(|_, v| *v != 0);
            let gcd = other.values().fold(0, |gcd, v| v.abs().gcd(gcd));
            other.values_mut().for_each(|v| *v /= gcd);
        }
        columns.insert(id, targets);
        rows[from] = equation;
    }
    let solve = |id| {
        let equation = &rows[columns[id][0]];
        format!(
            "{},{}",
            equation[T] / equation[id],
            equation[U] / equation[id]
        )
    };
    (solve("SHOVEL"), solve("X"))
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
