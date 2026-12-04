fn main() {
    println!("Day 4");
    let input = include_str!("../resource/input.txt");
    let result = part_1(input);
    println!("Part 1: {}", result);

    let result = part_2(input);
    println!("Part 2: {}", result);
}

fn part_1(input: &str) -> usize {
    input.lines().map(get_minimum_repeting_pattern).sum()
}

fn part_2(input: &str) -> usize {
    let input = input.lines().collect::<Vec<&str>>().join("");
    part_1(&input)
}

fn get_minimum_repeting_pattern(line: &str) -> usize {
    'outer: for pattern_len in 1..=line.len() {
        let mut pattern = line[..pattern_len]
            .to_owned()
            .chars()
            .collect::<Vec<char>>();

        for check in line.as_bytes().chunks(pattern_len).skip(1) {
            let check = str::from_utf8(check)
                .unwrap()
                .chars()
                .collect::<Vec<char>>();

            for index in 0..(check.len().min(pattern.len())) {
                let p = pattern[index];
                let c = check[index];

                match (p, c) {
                    ('?', '?') => (),
                    ('?', c) => {
                        pattern[index] = c;
                    }
                    (_, '?') => (),
                    (p, c) => {
                        if p != c {
                            continue 'outer;
                        }
                    }
                }
            }
        }

        return pattern.len();
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = include_str!("../resource/test.txt");
        let result = part_1(input);
        assert_eq!(result, 16);
    }

    #[test]
    fn test_part_2() {
        let input = include_str!("../resource/test_2.txt");
        let result = part_2(input);
        assert_eq!(result, 16);
    }
}
