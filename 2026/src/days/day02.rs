use std::cmp::Ordering;

pub fn run(input: String) {
    println!("{}", part_one(&input));
    println!("{}", part_two(&input));
}

const PATTERN: [char;6] = ['r','o','y','g','b','v'];

fn part_one(input: &str) -> usize {
    let mut count = 0;
    let mut curr = 0;

    for c in input.chars() {
        for i in 1..=6 {
            let next = (curr+i)%6;
            if PATTERN[next] == c {
                curr = next;
                count += i;
                break;
            }
        }
    }
    
    count
}

fn part_two(input: &str) -> usize {
    let mut chars = input.chars().collect::<Vec<char>>();
    chars.sort_by(|a,b| {
        match a {
            'r' => Ordering::Greater,
            'v' => match b {
                'r' => Ordering::Less,
                _ => Ordering::Greater,
            }
            'b' => match b {
                'r' | 'v' => Ordering::Less,
                _ => Ordering::Greater,
            }
            'g' => match b {
                'v' | 'b' | 'r' => Ordering::Less,
                _ => Ordering::Greater,
            }
            'y' => match b {
                'o' => Ordering::Greater,
                _ => Ordering::Less,
            }
            _ => Ordering::Less,
        }

    });
    chars.reverse();
    let formatted_input: String = chars.iter().collect();
    part_one(&formatted_input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_one_returns_correct_output() {
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn part_two_returns_correct_output() {
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}