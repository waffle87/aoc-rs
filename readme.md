# Advent of Code

This repository contains Rust solutions for [AoC](https://adventofcode.com) for years 2026 - present.

## Input Script

The [`init.sh`](init.sh) script can be used to automatically fetch the daily input. This script reads your session cookie from a `.env` file:

```sh
# .env

SESSION_ID=371fe5f3a0bb53914c8f8e97adfe06a7
```

1. After signing in, open any input page (eg. [adventofcode.com/2025/day/1/input](https://adventofcode.com/2025/day/1/input))
1. Obtain your `session` cookie from your browser's developer tools

Running this script will fetch the input file (timezone agnostically) and open a Python file and the data file in your `$EDITOR`.

Usage:

```sh
./init.sh           # today's AoC date
./init.sh 1         # day 1 of the current year
./init.sh 1 2025    # day 1 of 2025
```

## Running Solutions

The `default-members` configuration in `Cargo.toml` allows omitting whatever year it is set to.

```sh
cargo run --bin d01           # run a given day (debug mode, fast compile)
cargo run --release --bin d01 # run a given day (release mode, optimised for slower puzzles)
cargo test --bin d01          # run a given a day's tests

# run a specific year
cargo run -p y2025 --bin d01
cargo test -p y2025 --bin d01
```
