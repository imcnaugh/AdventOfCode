use std::collections::HashMap;
use std::num::ParseIntError;

fn main() {
    println!("Day 1");
    let input = include_str!("../resource/input.txt");
    let result_part_1 = part_1(input);
    let result_part_2 = part_2(input);
    println!("Part 1: {}", result_part_1);
    println!("Part 2: {}", result_part_2);
}

fn part_1(input: &str) -> usize {
    let sorted = parse_and_sort(input).unwrap();
    sorted.iter().rev().take(3).product()
}

fn part_2(input: &str) -> usize {
    let sorted = parse_and_sort(input).unwrap();
    sorted.iter().take(3).product()
}

fn parse_and_sort(input: &str) -> Result<Vec<usize>, ParseIntError> {
    let mut id_counts = HashMap::<usize, usize>::new();

    for line in input.lines() {
        *id_counts.entry(line.parse()?).or_default() += 1;
    }

    let mut sorted_ids: Vec<(usize, usize)> = id_counts.into_iter().collect();
    sorted_ids.sort_unstable_by_key(|&(_, c)| c);
    let sorted_ids = sorted_ids.into_iter().map(|(n, _)| n).collect();
    Ok(sorted_ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let input = include_str!("../resource/test.txt");
        assert_eq!(part_1(input), 186276);
    }

    #[test]
    fn part_2_test() {
        let input = include_str!("../resource/test.txt");
        assert_eq!(part_2(input), 193050);
    }
}
