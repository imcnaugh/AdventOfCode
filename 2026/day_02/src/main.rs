use std::collections::HashMap;

fn main() {
    println!("Day 2");
    let input = include_str!("../resource/input.txt");

    let result = part_1(input);

    println!("Part 1: {}", result);
}

fn part_1(input: &str) -> usize {
    let pattern = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dist = HashMap::<char, HashMap<char, usize>>::new();

    for (index, s) in pattern.iter().enumerate() {
        
        let mut dist_map = HashMap::<char, usize>::new();
        for next in 1..=pattern.len() {
            let next_index = (index + next) % pattern.len();
            dist_map.insert(pattern[next_index], next); 
        }

        dist.insert(*s, dist_map);
    }


    let mut total_distance = 0;
    let mut current_space = 'r';
    
    for n in input.chars() {
        let s_map = dist.get(&current_space).unwrap();
        let n_dist = s_map.get(&n).unwrap();
        total_distance += n_dist;
        current_space = n;
    }

    total_distance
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
}
