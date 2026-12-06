use std::collections::{HashMap, HashSet};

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
    println!("total lights: {}", map.len());

    let mut count = 0;
    while map.len() != 1 {
        let edges: HashSet<usize> = map.iter().filter(|m| m.1.len() < 4).map(|m| *m.0).collect();
        edges.iter().for_each(|e| {
            map.remove(&e);
        });
        map.iter_mut().for_each(|(_, v)| {
            edges.iter().for_each(|e| {
                v.remove(&e);
            })
        });
        count += 2;
    }
    println!("width: {}", count + 1);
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

    let corners: HashSet<usize> = map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();
    let mut edges: HashSet<usize> = map
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(k, _)| *k)
        .collect();
    corners.iter().for_each(|c| {
        edges.insert(*c);
    });
    let mut seen: HashSet<usize> = HashSet::new();
    let mut array: Vec<Vec<usize>> = vec![];
    let mut indexes: HashMap<usize, (usize, usize)> = HashMap::new();

    let first = corners.iter().next().unwrap();
    array.push(vec![]);
    array[0].push(*first);
    seen.insert(*first);
    indexes.insert(*first, (0, 0));

    let mut current = map.get(&first).unwrap().iter().next().unwrap();
    array.push(vec![]);
    array[1].push(*current);
    let mut x = 2;
    seen.insert(*current);
    indexes.insert(*current, (0, 1));

    loop {
        let connections = map.get(&current).unwrap();
        let next = connections
            .iter()
            .filter(|c| edges.contains(&c) && !seen.contains(&c))
            .next()
            .unwrap();
        array.push(vec![]);
        array[x].push(*next);
        seen.insert(*next);
        indexes.insert(*next, (0, x));

        if corners.contains(&next) {
            break;
        } else {
            current = next;
            x += 1;
        }
    }

    let len = array.len();
    let mut y = 0;
    loop {
        let is_done = map
            .get(&array[0][y])
            .unwrap()
            .iter()
            .filter(|c| !seen.contains(&c))
            .peekable()
            .peek()
            .is_none();
        if is_done {
            break;
        }

        for x in 0..len {
            let option = map.get(&array[x][y]);
            let next = option
                .unwrap()
                .iter()
                .filter(|c| !seen.contains(&c))
                .next()
                .unwrap();
            array[x].push(*next);
            seen.insert(*next);
            indexes.insert(*next, (x, y));
        }
        y += 1;
    }

    let one_pos = indexes.get(&1).unwrap();
    let two_pos = indexes.get(&2).unwrap();
    let thr_pos = indexes.get(&3).unwrap();
    let tar_position = indexes.get(&2026).unwrap();

    println!("1: {:?}", one_pos);
    println!("2: {:?}", two_pos);
    println!("3: {:?}", thr_pos);
    println!("t: {:?}", tar_position);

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
