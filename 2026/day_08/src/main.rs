fn main() {
    let seed = String::from("tqwjdmvk");
    let start = 1622;
    let len = 16;

    let word = part_1(seed.clone(), start, len);
    println!("Part 1: {word}");
    
    let word = part_1(seed, (start + 100000000000060), len);
    println!("Part 2: {word}");
}

fn part_1(seed: String, start: usize, len: usize) -> String {
    let mut seed = seed.chars().collect::<Vec<char>>();
    let mut n = 0;
    while seed.len() < (start + len) {
        let chars: Vec<char> = seed[n..(n+n+1)].iter().map(|c| c.clone()).rev().collect();
        for c in chars {
            seed.push(c);
        }
        n += 1;
    }
    seed[(start - 1)..(start + len - 1)].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let word = part_1(String::from("abcde"), 60, 8);
        assert_eq!(word, "dceacbed");
    }
}
