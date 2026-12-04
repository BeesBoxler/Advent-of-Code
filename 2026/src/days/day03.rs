// Clippy complains about us using coordinates to index the map,
// we want to allow this instead of iterating over the collection
#![allow(clippy::needless_range_loop)]

use core::{cmp::min, fmt::Display};

pub fn run(input: String) {
    println!("{}", part_one(&input));
    println!("{}", part_two(&input));
}

#[derive(Eq, PartialEq)]
enum MapPoint {
    Tree,
    Ground,
}

impl From<char> for MapPoint {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => panic!("Malformed input"),
        }
    }
}

impl Display for MapPoint {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                MapPoint::Ground => " ",
                MapPoint::Tree => "🌲",
            }
        )
    }
}

struct TreeMap(Vec<Vec<MapPoint>>);

impl From<&str> for TreeMap {
    fn from(input: &str) -> Self {
        TreeMap(
            input
                .lines()
                .map(|line| line.chars().map(|c| c.into()).collect())
                .collect(),
        )
    }
}

impl Display for TreeMap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for line in &self.0 {
            for item in line {
                write!(f, "{item}")?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

fn part_one(input: &str) -> u32 {
    let map: TreeMap = input.into();
    let width = map.0[0].len();
    let height = map.0.len();
    let mut count = 0;

    for y1 in 0..height {
        for x1 in 0..width {
            if map.0[y1][x1] == MapPoint::Tree {
                for x2 in x1 + 1..width {
                    if map.0[y1][x2] == MapPoint::Tree {
                        for y2 in y1 + 1..height {
                            if map.0[y2][x1] == MapPoint::Tree
                                && map.0[y2][x2] == MapPoint::Tree
                                && y2 - y1 == x2 - x1
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

fn part_two(input: &str) -> u32 {
    let map: TreeMap = input.into();
    let width = map.0[0].len();
    let height = map.0.len();
    let mut count = 0;

    for y1 in 0..height {
        for x1 in 0..width {
            if map.0[y1][x1] == MapPoint::Tree {
                'main: for x2 in x1 + 1..width {
                    for y2 in y1..min(y1 + x1 + 1, height) {
                        if map.0[y2][x2] == MapPoint::Tree {
                            let dx = x2 - x1;
                            let dy = y2 - y1;

                            let y3 = y2 + dx;

                            if x2 < dy || y3 >= height {
                                continue 'main;
                            }

                            let x3 = x2 - dy;

                            if map.0[y3][x3] != MapPoint::Tree {
                                continue 'main;
                            }

                            if x3 < dx || y3 < dy {
                                continue 'main;
                            }

                            if map.0[y3 - dy][x3 - dx] == MapPoint::Tree {
                                count += 1
                            }
                        }
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_one_returns_correct_output() {
        let inputs = vec![
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
        ];
        for (test, expectation) in inputs {
            assert_eq!(part_one(test), expectation);
        }
    }

    #[test]
    fn part_two_returns_correct_output() {
        let inputs = vec![
            (
                "....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
        ];
        for (test, expectation) in inputs {
            println!("{test}");
            assert_eq!(part_two(test), expectation);
        }
    }
}
