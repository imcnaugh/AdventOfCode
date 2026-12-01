use std::collections::HashMap;

fn main() {
    let input = include_str!("../resource/input.txt");
    let result_part_1 = part_1(input);
    let result_part_2 = part_2(input);
    println!("Part 1: {}", result_part_1);
    println!("Part 2: {}", result_part_2);
}

fn part_1(input: &str) -> usize {
    let mut map = HashMap::<usize, usize>::new();

    input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|i| {
            let cur = map.entry(i).or_insert(0);
            *cur += 1;
        });

    let mut sorted = map.iter().collect::<Vec<(&usize, &usize)>>();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    sorted.iter().take(3).map(|x| x.0).product()
}

fn part_2(input: &str) -> usize {
    let mut map = HashMap::<usize, usize>::new();

    input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|i| {
            let cur = map.entry(i).or_insert(0);
            *cur += 1;
        });

    let mut sorted = map.iter().collect::<Vec<(&usize, &usize)>>();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    sorted.iter().take(3).map(|x| x.0).product()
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
