fn main() {
    let input = include_str!("../resource/input.txt");
    let result = part_1(input);
    println!("Part 1: {}", result);
}

fn part_1(input: &str) -> u8 {
    println!("{input}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let input = include_str!("../resource/test.txt");
        assert_eq!(part_1(input), 0);
    }
}