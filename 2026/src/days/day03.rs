use core::fmt::Display;

pub fn run(input: String) {
    println!("{}", part_one(&input));
    println!("{}", part_two(&input));
}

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
                MapPoint::Ground => ".",
                MapPoint::Tree => "#",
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
                let _ = write!(f, "{item}");
            }
            let _ = writeln!(f);
        }

        Ok(())
    }
}

fn part_one(input: &str) -> u32 {
    let map: TreeMap = input.into();

    println!("{map}");
    0
}

fn part_two(_input: &str) -> u32 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "";

    #[test]
    fn part_one_returns_correct_output() {
        let inputs = vec![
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
    #[ignore]
    fn part_two_returns_correct_output() {
        assert_eq!(part_two(INPUT), 0);
    }
}
