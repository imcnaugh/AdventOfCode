fn main() {
    println!("Day 2");
    let input = include_str!("../resource/input.txt");

    let result = part_1(input);

    println!("Part 1: {}", result);
}

fn part_1(input: &str) -> usize {
    println!("{input}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let input = include_str!("../resource/test.txt");
        let result = part_1(input);
        assert_eq!(result, 0);
    }
}
