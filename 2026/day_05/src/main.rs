use std::collections::HashSet;

fn main() {
    let result = part_1();
    println!("Part 1: {result}");

    let result = part_2();
    println!("Part 2: {result}");
}

fn part_1() -> usize {
    let buttons = build_options();
    let mut values = HashSet::new();
    rec_push_buttons(0, 0, &buttons, &mut values);
    values.iter().sum()
}

fn rec_push_buttons<'a>(
    depth: u8,
    current: usize,
    buttons: &Vec<fn(usize) -> usize>,
    values: &mut HashSet<usize>,
) {
    if depth >= 3 {
        return;
    }

    for button in buttons {
        let result = button(current);
        values.insert(result);

        rec_push_buttons(depth + 1, result, buttons, values);
    }
}

fn part_2() -> usize {
    let buttons = build_options();
    let mut values = HashSet::new();
    part_2_rec(0, &buttons, &mut values);
    values.iter().sum()
}

fn part_2_rec(current: usize, buttons: &Vec<fn(usize) -> usize>, values: &mut HashSet<usize>) {
    for button in buttons {
        let result = button(current);

        if result >= 10000 || values.contains(&result) {
            continue;
        }

        values.insert(result);
        part_2_rec(result, buttons, values);
    }
}

fn build_options() -> Vec<fn(usize) -> usize> {
    vec![
        times_9,
        times_6,
        replace_0_with_5,
        replace_1_with_9,
        append_9,
        append_6,
        divide_by_2,
        to_oct,
        bksp,
    ]
}

fn times_9(input: usize) -> usize {
    input * 9
}

fn times_6(input: usize) -> usize {
    input * 6
}

fn replace_0_with_5(input: usize) -> usize {
    replace('0', '5', input)
}

fn replace_1_with_9(input: usize) -> usize {
    replace('1', '9', input)
}

fn append_9(input: usize) -> usize {
    append('9', input)
}

fn append_6(input: usize) -> usize {
    append('6', input)
}

fn divide_by_2(input: usize) -> usize {
    input / 2
}

fn to_oct(input: usize) -> usize {
    format!("{input:o}").parse::<usize>().unwrap()
}

fn bksp(input: usize) -> usize {
    match input {
        x if x < 10 => 0,
        x => {
            let as_str = x.to_string();
            as_str[..(as_str.len() - 1)].parse::<usize>().unwrap()
        }
    }
}

fn replace(from: char, to: char, input: usize) -> usize {
    let as_str = input.to_string();
    as_str
        .chars()
        .map(|c| if c == from { to } else { c })
        .collect::<String>()
        .parse::<usize>()
        .unwrap()
}

fn append(digit: char, input: usize) -> usize {
    match input {
        0 => digit.to_digit(10).unwrap().try_into().unwrap(),
        _ => format!("{input}{digit}").parse::<usize>().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_test() {
        let buttons = vec![
            times_9,
            append_9,
            replace_1_with_9,
            divide_by_2,
            to_oct,
            bksp,
        ];
        let mut values = HashSet::<usize>::new();
        rec_push_buttons(0, 0, &buttons, &mut values);
        let result = values.iter().sum::<usize>();
        assert_eq!(result, 4268);
    }

    #[test]
    fn part_2_test() {
        let buttons = vec![
            times_9,
            append_9,
            replace_1_with_9,
            divide_by_2,
            to_oct,
            bksp,
        ];
        let mut values = HashSet::<usize>::new();
        part_2_rec(0, &buttons, &mut values);
        let result = values.iter().sum::<usize>();
        assert_eq!(result, 35332647);
    }

    #[test]
    fn test_replace() {
        assert_eq!(5, replace_0_with_5(0));
    }

    #[test]
    fn test_append_9() {
        assert_eq!(append_9(0), 9);
        assert_eq!(append_9(9), 99);
    }

    #[test]
    fn test_divide_by_2() {
        assert_eq!(divide_by_2(5), 2);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(bksp(9), 0);
        assert_eq!(bksp(90), 9);
    }

    #[test]
    fn test_to_oct() {
        assert_eq!(to_oct(123), 173);
        assert_eq!(to_oct(173), 255);
    }
}
