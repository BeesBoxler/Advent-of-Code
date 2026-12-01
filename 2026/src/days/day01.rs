use std::collections::HashMap;

pub fn run(input: String) {
    println!("{}", part_one(&input));
    println!("{}", part_two(&input));
}

fn read_input(input: &str) -> Vec<(u32,u32)> {
    let mut map: HashMap<u32, u32> = HashMap::new();
    input.lines().into_iter().for_each(|line| {
        let v = line.parse::<u32>().unwrap();

        *map.entry(v).or_default() +=1;
    });

    map.iter().map(|(a,b)| (*a,*b)).collect::<Vec<_>>()
}

fn part_one(input: &str) -> u32 {
    let mut counts = read_input(input);
    counts.sort_by(|(_,a), (_,b)| b.cmp(a));

    counts[..3].iter().map(|(v,_)| *v).product()
}

fn part_two(input: &str) -> u32 {
    let mut counts = read_input(input);
    counts.sort_by(|(_,a), (_,b)| a.cmp(b));

    counts[..3].iter().map(|(v,_)| *v).product()
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_one_returns_correct_output() {
        assert_eq!(part_one(INPUT), 186276);
    }

    #[test]
    fn part_two_returns_correct_output() {
        assert_eq!(part_two(INPUT), 193050);
    }
}
