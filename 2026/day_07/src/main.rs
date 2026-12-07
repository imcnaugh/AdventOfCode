use crate::Inst::{LocAt, LocBetween, LocFrom};
use regex::Regex;
use std::collections::HashMap;

fn main() {
    println!("Day 7:");
    let input = include_str!("../resource/input.txt");

    let result = part_1(input);
    println!("Part 1: {result}");

    let result = part_2(input);
    println!("Part 2: {result}");
}

#[derive(Debug, Clone)]
enum Inst {
    LocAt {
        name: String,
        x: i32,
        y: i32,
    },
    LocFrom {
        name: String,
        rel: String,
        x_diff: i32,
        y_diff: i32,
    },
    LocBetween {
        name: String,
        rel_a: String,
        rel_b: String,
    },
}

fn part_1(input: &str) -> String {
    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relation: HashMap<String, Vec<String>> = HashMap::new();

    let at_re = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let fr_re = Regex::new(r"^(\w+) is \+?(-?\d+),\+?(-?\d+) from (\w+)$").unwrap();
    let be_re = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let parsed_inputs: HashMap<String, Inst> = input
        .lines()
        .map(|line| match line {
            l if at_re.is_match(l) => {
                let caps = at_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let x = &caps[2].parse::<i32>().unwrap();
                let y = &caps[3].parse::<i32>().unwrap();
                LocAt {
                    name: n,
                    x: *x,
                    y: *y,
                }
            }
            l if fr_re.is_match(l) => {
                let caps = fr_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let rel = caps[4].to_string();
                let xd = &caps[2].parse::<i32>().unwrap();
                let yd = &caps[3].parse::<i32>().unwrap();
                LocFrom {
                    name: n,
                    rel: rel,
                    x_diff: *xd,
                    y_diff: *yd,
                }
            }
            l if be_re.is_match(l) => {
                let caps = be_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let a = caps[2].to_string();
                let b = caps[3].to_string();
                LocBetween {
                    name: n,
                    rel_a: a,
                    rel_b: b,
                }
            }
            _ => panic!(),
        })
        .map(|inst| {
            let name = match &inst {
                LocAt { name, .. } => name,
                LocFrom { name, .. } => name,
                LocBetween { name, .. } => name,
            };
            (name.clone(), inst)
        })
        .collect();
    println!("{:?}", parsed_inputs.get("SHOVEL"));

    let names: Vec<String> = parsed_inputs.iter().map(|a| a.0.clone()).collect();

    for name in names {
        try_place(&name, &parsed_inputs, &mut locations, &mut relation);
    }

    let shovel_location = locations.get("SHOVEL").unwrap();
    format!("{},{}", shovel_location.0, shovel_location.1).to_string()
}

fn try_place(
    inst_name: &str,
    inst: &HashMap<String, Inst>,
    loc: &mut HashMap<String, (i32, i32)>,
    relations: &mut HashMap<String, Vec<String>>,
) {
    if loc.contains_key(inst_name) {
        return;
    }

    match inst.get(inst_name).unwrap() {
        LocAt { name, x, y } => {
            loc.insert(name.clone(), (*x, *y));

            if let Some(ra) = relations.get(inst_name).cloned() {
                for r in &ra {
                    try_place(r, inst, loc, relations);
                }
            }
        }
        LocFrom {
            name,
            rel,
            x_diff,
            y_diff,
        } => match loc.get(rel) {
            Some(r) => {
                let (rx, ry) = *r;
                loc.insert(name.clone(), (rx + x_diff, ry + y_diff));

                if let Some(ra) = relations.get(inst_name).cloned() {
                    for r in &ra {
                        try_place(r, inst, loc, relations);
                    }
                }
            }
            None => {
                relations.entry(rel.clone()).or_default().push(name.clone());
            }
        },
        LocBetween { name, rel_a, rel_b } => {
            let a = loc.get(rel_a);
            let b = loc.get(rel_b);
            match (a, b) {
                (Some(a), Some(b)) => {
                    let x = (a.0 + b.0) / 2;
                    let y = (a.1 + b.1) / 2;
                    loc.insert(name.clone(), (x, y));

                    if let Some(ra) = relations.get(inst_name).cloned() {
                        for r in &ra {
                            try_place(r, inst, loc, relations);
                        }
                    }
                }
                _ => {
                    relations
                        .entry(rel_a.clone())
                        .or_default()
                        .push(name.clone());
                    relations
                        .entry(rel_b.clone())
                        .or_default()
                        .push(name.clone());
                }
            }
        }
    }
}

fn part_2(input: &str) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = include_str!("../resource/test.txt");
        let result = part_1(input);
        assert_eq!(result, "10185,13797");
    }
}
