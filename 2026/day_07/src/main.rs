use crate::Inst::{LocAt, LocBetween, LocFrom};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use z3::ast::Real;
use z3::Solver;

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

impl Inst {
    fn can_be_solved(&self, locations: &HashMap<String, (i32, i32)>) -> bool {
        match self {
            LocAt { .. } => true,
            LocFrom { rel, .. } => locations.contains_key(rel),
            LocBetween { rel_a, rel_b, .. } => locations.contains_key(rel_a) && locations.contains_key(rel_b),
        }
    }

    fn solve(&self, locations: &mut HashMap<String, (i32, i32)>) {
        match self {
            LocAt { name, x, y } => {
                locations.insert(name.clone(), (*x, *y));
            }
            LocFrom {
                name,
                rel,
                x_diff,
                y_diff,
            } => {
                let rel = locations.get(rel).unwrap();
                locations.insert(name.clone(), (rel.0 + x_diff, rel.1 + y_diff));
            }
            LocBetween { name, rel_a, rel_b } => {
                let rel_a = locations.get(rel_a).unwrap();
                let rel_b = locations.get(rel_b).unwrap();
                let x = (rel_a.0 + rel_b.0) / 2;
                let y = (rel_a.1 + rel_b.1) / 2;
                locations.insert(name.clone(), (x, y));
            }
        }
    }

    fn get_name(&self) -> &str {
        match self {
            LocAt { name, .. } => name,
            LocFrom { name, .. } => name,
            LocBetween { name, .. } => name,
        }
    }

    fn get_nodes(&self) -> Vec<&str> {
        match self {
            LocAt { name, .. } => vec![name],
            LocFrom { name, rel, .. } => vec![name, rel],
            LocBetween { name, rel_a, rel_b, .. } => vec![name, rel_a, rel_b],
        }
    }
}

fn part_1(input: &str) -> String {
    let inst = parse_input_to_list_of_inst(input);
    let locations = get_all_locations(inst);

    let shovel_location = locations.get("SHOVEL").unwrap();
    format!("{},{}", shovel_location.0, shovel_location.1).to_string()
}

fn part_2(input: &str) -> String {
    let inst = parse_input_to_list_of_inst(input);
    let nodes: HashSet<String> = inst.iter().flat_map(Inst::get_nodes).map(String::from).collect();
    let locations: HashMap<String, (Real, Real)> = nodes.iter().map(|n| {
        (n.clone(), (
                Real::new_const(format!("{n}_x")),
                Real::new_const(format!("{n}_y")),
            ),
        )
    }).collect();
    let solver = Solver::new();
    for i in &inst {
        add_constraint(i, &locations, &solver);
    }
    solver.check();
    let model = solver.get_model().unwrap();
    let (x, y) = &locations["X"];
    let x = model.eval(x, true).unwrap().as_rational().unwrap().0;
    let y = model.eval(y, true).unwrap().as_rational().unwrap().0;
    format!("{x},{y}").to_string()
}

fn add_constraint(
    inst: &Inst,
    locations: &HashMap<String, (Real, Real)>,
    solver: &Solver,
) {
    let num = |v: i32| Real::from_rational(v as i64, 1);
    match inst {
        LocAt { name, x, y } => {
            let (lx, ly) = &locations[name];
            solver.assert(lx.eq(num(*x)));
            solver.assert(ly.eq(num(*y)));
        }
        LocFrom {
            name,
            rel,
            x_diff,
            y_diff,
        } => {
            let (nx, ny) = &locations[name];
            let (rx, ry) = &locations[rel];

            solver.assert(nx.eq(rx + num(*x_diff)));
            solver.assert(ny.eq(ry + num(*y_diff)));
        }
        LocBetween {
            name,
            rel_a,
            rel_b,
        } => {
            let (nx, ny) = &locations[name];
            let (ax, ay) = &locations[rel_a];
            let (bx, by) = &locations[rel_b];

            solver.assert((nx * num(2)).eq(&(ax + bx)));
            solver.assert((ny * num(2)).eq(&(ay + by)));
        }
    }
}

fn parse_input_to_list_of_inst(input: &str) -> Vec<Inst> {
    let at_re = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let fr_re = Regex::new(r"^(\w+) is \+?(-?\d+),\+?(-?\d+) from (\w+)$").unwrap();
    let be_re = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let inst: Vec<Inst> = input
        .lines()
        .map(|line| match line {
            l if at_re.is_match(l) => {
                let caps = at_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let x = &caps[2].parse::<i32>().unwrap();
                let y = &caps[3].parse::<i32>().unwrap();
                vec![LocAt {
                    name: n,
                    x: *x,
                    y: *y,
                }]
            }
            l if fr_re.is_match(l) => {
                let caps = fr_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let rel = caps[4].to_string();
                let xd = &caps[2].parse::<i32>().unwrap();
                let yd = &caps[3].parse::<i32>().unwrap();
                vec![
                    LocFrom {
                        name: n.clone(),
                        rel: rel.clone(),
                        x_diff: *xd,
                        y_diff: *yd,
                    }
                ]
            }
            l if be_re.is_match(l) => {
                let caps = be_re.captures(l).unwrap();
                let n = caps[1].to_string();
                let a = caps[2].to_string();
                let b = caps[3].to_string();
                vec![
                    LocBetween {
                        name: n.clone(),
                        rel_a: a.clone(),
                        rel_b: b.clone(),
                    }
                ]
            }
            _ => panic!(),
        })
        .flatten()
        .collect();
    inst
}

fn get_all_locations(inst: Vec<Inst>) -> HashMap<String, (i32, i32)> {
    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut solved: HashSet<String> = HashSet::new();
    loop {
        let insta_that_can_be_solved: Vec<&Inst> = inst
            .iter()
            .filter(|i| !solved.contains(i.get_name()) && i.can_be_solved(&locations))
            .collect();
        if insta_that_can_be_solved.len() == 0 {
            break;
        }
        for i in insta_that_can_be_solved {
            i.solve(&mut locations);
            solved.insert(i.get_name().to_string());
        }
    }
    locations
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
