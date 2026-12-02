use std::collections::HashMap;

fn main() {
    println!("Day 2");
    let input = include_str!("../resource/input.txt");

    let result = part_1(input);

    println!("Part 1: {}", result);

    let result = part_2(input);
    println!("Part 2: {}", result);
}

fn generate_distance_map() -> HashMap<(char, char), usize> {
    let pattern = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dist = HashMap::<(char, char), usize>::new();

    for (index, s) in pattern.iter().enumerate() {
        for next in 1..=pattern.len() {
            let next_index = (index + next) % pattern.len();
            dist.insert((*s, pattern[next_index]), next);
        }
    }
    dist
}

fn part_1(input: &str) -> usize {
    let dist = generate_distance_map();
    let mut previous = 'r';

    input
        .chars()
        .map(|c| {
            let t = dist.get(&(previous, c)).unwrap();
            previous = c;
            *t
        })
        .sum()
}

fn part_2(input: &str) -> usize {
    let mut mapped_input: Vec<(usize, char)> = input
        .chars()
        .map(|c| match c {
            'r' => (0, 'r'),
            'o' => (5, 'o'),
            'y' => (4, 'y'),
            'g' => (3, 'g'),
            'b' => (2, 'b'),
            'v' => (1, 'v'),
            _ => panic!("unexpected input"),
        })
        .collect();
    mapped_input.sort_unstable_by_key(|&(c, _)| c);
    let new_input: String = mapped_input.iter().map(|&(_, c)| c).collect();
    part_1(&new_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let input = include_str!("../resource/test.txt");
        let result = part_1(input);
        assert_eq!(result, 11);
    }

    #[test]
    fn part_2_test() {
        let input = String::from("roygbvroygbvroygbv");
        let result = part_2(&input);
        assert_eq!(result, 103);
    }
}
