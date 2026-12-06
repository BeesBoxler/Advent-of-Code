use core::{
    convert::From,
    fmt::{Debug, Display},
};
use itertools::Itertools;

pub fn run(input: String) {
    println!("{}", part_one(&input));
    println!("{}", part_two(&input));
}

fn to_octal(n: usize) -> usize {
    let mut qi = n;
    let mut r: Vec<usize> = vec![];

    while qi > 0 {
        r.push(qi % 8);
        qi = qi / 8;
    }

    r.reverse();

    r.iter().fold(0, |a, v| a * 10 + v)
}

fn replace(n: usize, replace: usize, with: usize) -> usize {
    let mut qi = n;
    let mut r: Vec<usize> = vec![];

    while qi > 0 {
        r.push(if qi % 10 == replace { with } else { qi % 10 });
        qi = qi / 10;
    }

    r.reverse();
    r.iter().fold(0, |a, v| a * 10 + v)
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Instruction {
    Add(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Add(x) => write!(f, "[{x}]"),
            Instruction::Mult(x) => write!(f, "[*{x}]"),
            Instruction::Div(x) => write!(f, "[/{x}]"),
            Instruction::Replace(x, y) => write!(f, "[{x}->{y}]"),
            Instruction::Oct => write!(f, "[oct]"),
            Instruction::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Debug for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self}")
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        match value {
            "[oct]" => Self::Oct,
            "[bksp]" => Self::Bksp,
            _ => {
                let mut chars = value.chars();
                chars.next(); //dispose '['
                let next = chars.next().unwrap();

                if next == '/' {
                    return Self::Div(chars.next().unwrap() as usize - 48);
                } else if next == '*' {
                    return Self::Mult(chars.next().unwrap() as usize - 48);
                } else if next as usize > 47 && next as usize <= 57 {
                    if chars.next().unwrap() == '-' {
                        chars.next();
                        return Self::Replace(
                            next as usize - 48,
                            chars.next().unwrap() as usize - 48,
                        );
                    } else {
                        return Self::Add(next as usize - 48);
                    }
                }

                Self::Add(0)
            }
        }
    }
}

impl Instruction {
    fn apply(&self, value: usize) -> usize {
        match self {
            Instruction::Add(addend) => value * 10 + addend,
            Instruction::Mult(factor) => value * factor,
            Instruction::Div(divisor) => value / divisor,
            Instruction::Replace(original, with) => replace(value, *original, *with),
            Instruction::Oct => to_octal(value),
            Instruction::Bksp => value / 10,
        }
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .split(' ')
        .map(|instruction| instruction.into())
        .collect()
}

fn part_one(input: &str) -> usize {
    parse_input(input)
        .repeat(3)
        .iter()
        .permutations(3)
        .map(|combination| combination.iter().fold(0, |a, i| i.apply(a)))
        .unique()
        .sum()
}

fn part_two(_input: &str) -> u32 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn replace_returns_correct_output() {
        let values = [(123, 1, 8, 823), (123, 4, 3, 123), (456, 5, 6, 466)];

        for (value, original, with, expect) in values {
            assert_eq!(replace(value, original, with), expect);
        }
    }

    #[test]
    fn to_octal_returns_correct_output() {
        let values = [(15, 17), (31, 37), (69, 105), (127, 177)];

        for (decimal, octal) in values {
            assert_eq!(to_octal(decimal), octal)
        }
    }

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part_one_returns_correct_output() {
        assert_eq!(part_one(INPUT), 4268);
    }

    #[test]
    #[ignore]
    fn part_two_returns_correct_output() {
        assert_eq!(part_two(INPUT), 0);
    }
}

