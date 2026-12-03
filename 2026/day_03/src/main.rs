fn main() {
    println!("Day 3");
    let input = include_str!("../resource/input.txt");
    let result = part_1(input);
    println!("Part 1: {}", result);
    let result = part_2(input);
    println!("Part 2: {}", result);
}

fn part_1(input: &str) -> usize {
    let grid = parse_to_grid(input);

    let height = grid.len();
    let width = grid[0].len();

    let max_square_len = height.max(width);

    let mut total_squares = 0;

    for square_len in 1..=max_square_len {
        for y in 0..(width - square_len) {
            for x in 0..(height - square_len) {
                let square = get_square_corner_indexes((x, y), square_len)
                    .iter()
                    .map(|index| grid[index.0][index.1])
                    .all(|x| x);
                if square {
                    total_squares += 1;
                }
            }
        }
    }

    total_squares
}

fn part_2(input: &str) -> usize {
    let grid = parse_to_grid(input);

    let height = grid.len();
    let width = grid[0].len();

    let max_square_len = height.max(width);

    let mut total_squares = 0;

    for square_len in 1..=max_square_len {
        for y in 0..(width - square_len) {
            for x in 0..(height - square_len) {
                let indexes = get_all_square_indexes_from_bottom_left((x, y), square_len);
                for index in indexes {
                    let square = index.iter().map(|i| grid[i.0][i.1]).all(|x| x);
                    if square {
                        total_squares += 1;
                    }
                }
                // TODO fill this out
            }
        }
    }

    total_squares
}

fn get_square_corner_indexes(
    bottom_left: (usize, usize),
    square_len: usize,
) -> Vec<(usize, usize)> {
    vec![
        (bottom_left.0, bottom_left.1),
        (bottom_left.0 + square_len, bottom_left.1),
        (bottom_left.0, bottom_left.1 + square_len),
        (bottom_left.0 + square_len, bottom_left.1 + square_len),
    ]
}

fn get_all_square_indexes_from_bottom_left(
    bottom_left: (usize, usize),
    square_len: usize,
) -> Vec<Vec<(usize, usize)>> {
    (0..square_len)
        .map(|offset| {
            vec![
                (bottom_left.0 + offset, bottom_left.1),
                (bottom_left.0 + square_len, bottom_left.1 + offset),
                (bottom_left.0, bottom_left.1 + square_len - offset),
                (
                    bottom_left.0 + square_len - offset,
                    bottom_left.1 + square_len,
                ),
            ]
        })
        .collect()
}

fn parse_to_grid(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    _ => false,
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test_1() {
        let input = include_str!("../resource/test_1.txt");
        let result = part_1(input);
        assert_eq!(result, 1);
    }

    #[test]
    fn part_1_test_2() {
        let input = include_str!("../resource/test_2.txt");
        let result = part_1(input);
        assert_eq!(result, 2);
    }

    #[test]
    fn part_1_test_3() {
        let input = include_str!("../resource/test_3.txt");
        let result = part_1(input);
        assert_eq!(result, 5);
    }

    #[test]
    fn part_1_test_4() {
        let input = include_str!("../resource/test_4.txt");
        let result = part_1(input);
        assert_eq!(result, 30);
    }

    #[test]
    fn part_2_test_1() {
        let input = include_str!("../resource/test_5.txt");
        let result = part_2(input);
        assert_eq!(result, 1);
    }

    #[test]
    fn part_2_test_2() {
        let input = include_str!("../resource/test_6.txt");
        let result = part_2(input);
        assert_eq!(result, 6);
    }

    #[test]
    fn part_2_test_3() {
        let input = include_str!("../resource/test_7.txt");
        let result = part_2(input);
        assert_eq!(result, 196);
    }

    #[test]
    #[ignore]
    fn test_get_all_square_indexes_from_bottom_left() {
        let idk = get_all_square_indexes_from_bottom_left((0, 0), 2);
        println!("{:?}", idk);
        assert!(false);
    }
}
