use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    println!("Day 6");

    let input = include_str!("../resource/input.txt");
    let result = part_1(input);
    println!("Part 1: {}", result);

    let result = part_2(input);
    println!("Part 2: {}", result);
}

fn part_1(input: &str) -> usize {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.lines().for_each(|line| {
        let (id, connections) = parse_line(line);

        let entries = map.entry(id).or_insert(HashSet::new());
        connections.iter().for_each(|c| {
            entries.insert(*c);
        });
        for c in connections {
            let reverse = map.entry(c).or_insert(HashSet::new());
            reverse.insert(id);
        }
    });

    while map.len() != 1 {
        let edges: HashSet<usize> = map.iter().filter(|m| m.1.len() < 4).map(|m| *m.0).collect();
        edges.iter().for_each(|e| {
            map.remove(&e);
        });
        map.iter_mut().for_each(|(_, v)| {
            edges.iter().for_each(|e| {
                v.remove(&e);
            })
        })
    }
    *map.iter().next().unwrap().0
}

fn part_2(input: &str) -> usize {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.lines().for_each(|line| {
        let (id, connections) = parse_line(line);

        let entries = map.entry(id).or_insert(HashSet::new());
        connections.iter().for_each(|c| {
            entries.insert(*c);
        });
        for c in connections {
            let reverse = map.entry(c).or_insert(HashSet::new());
            reverse.insert(id);
        }
    });

    let one = map.get(&1).unwrap();
    let two = map.get(&2).unwrap();
    let thr = map.get(&3).unwrap();

    println!("one: {:?}", one);
    println!("two: {:?}", two);
    println!("thr: {:?}", thr);
    0
}

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (id, connections) = line.split_once('-').unwrap();
    let connections = connections
        .split(',')
        .map(|c| c.parse::<usize>().unwrap())
        .collect();
    (id.parse::<usize>().unwrap(), connections)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = include_str!("../resource/test.txt");
        let result = part_1(input);
        assert_eq!(result, 6);
    }
}
