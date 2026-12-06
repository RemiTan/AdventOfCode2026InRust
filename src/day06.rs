use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{self, Read},
};

pub fn solution() {
    let mut input = String::new();

    println!("Enter your input:");
    io::stdin().read_to_string(&mut input).unwrap();

    let mut neighbors_hashmap: HashMap<u32, HashSet<u32>> = HashMap::new();

    input.trim().lines().for_each(|line| {
        let (node, raw_neighbors) = line.split_once("-").unwrap();
        let node: u32 = node.parse().unwrap();

        let raw_neighbors: Vec<u32> = raw_neighbors
            .split(",")
            .map(|neighbor| {
                let neighbor: u32 = neighbor.parse().unwrap();

                let neighbors = neighbors_hashmap.entry(neighbor).or_default();
                neighbors.insert(node);

                neighbor
            })
            .collect();

        let neighbors = neighbors_hashmap.entry(node).or_default();

        neighbors.extend(raw_neighbors);
    });

    let corners = find_corners(&neighbors_hashmap);
    for &corner in corners.iter() {
        let map = construct_map(&mut neighbors_hashmap, corner);
        let middle = neighbors_hashmap.len().isqrt() / 2;
        println!("Part 1: center: {:#?}", map[middle][middle]);
        println!("Part 2: light_id at 0, 0: {:#?}", corner);
        println!("Part 2: coordinate of 1: {:#?}", find_light(&map, 1));
        println!("Part 2: coordinate of 2: {:#?}", find_light(&map, 2));
        println!("Part 2: coordinate of 3: {:#?}", find_light(&map, 3));
        println!("Part 2: coordinate of 2026: {:#?}", find_light(&map, 2026));
    }
}

fn find_corners(neighbors_hashmap: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
    neighbors_hashmap
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect()
}

fn find_light(map: &[Vec<u32>], light_id: u32) -> (usize, usize) {
    let position = map.iter().enumerate().find_map(|(i, row)| {
        row.iter()
            .position(|&value| value == light_id)
            .map(|j| (i, j))
    });

    position.unwrap()
}

fn construct_map(neighbors_hashmap: &mut HashMap<u32, HashSet<u32>>, corner: u32) -> Vec<Vec<u32>> {
    let width = neighbors_hashmap.len().isqrt();
    let height = neighbors_hashmap.len().isqrt();
    let mut map: Vec<Vec<u32>> = vec![vec![0; width]; height];

    map[0][0] = corner;

    let mut seen: HashSet<u32> = HashSet::new();
    seen.insert(corner);

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

    queue.push_back((0, 1));
    queue.push_back((1, 0));

    while let Some((i, j)) = queue.pop_front() {
        if map[i][j] != 0 {
            continue;
        }

        let mut possible_nodes: HashSet<u32>;

        if i == 0 && j > 0 {
            // on the top edge of the map
            possible_nodes = neighbors_hashmap.entry(map[0][j - 1]).or_default().clone();
            if j > 1 {
                possible_nodes = possible_nodes
                    .difference(neighbors_hashmap.entry(map[1][j - 2]).or_default())
                    .copied()
                    .collect();
            }
        } else if j == 0 && i > 0 {
            // on the the left edge of the map
            possible_nodes = neighbors_hashmap.entry(map[i - 1][0]).or_default().clone();

            if i > 1 {
                possible_nodes = possible_nodes
                    .difference(neighbors_hashmap.entry(map[i - 2][1]).or_default())
                    .copied()
                    .collect();
            }
        } else {
            let top_parent: HashSet<u32> =
                neighbors_hashmap.entry(map[i - 1][j]).or_default().clone();
            let left_parent: HashSet<u32> =
                neighbors_hashmap.entry(map[i][j - 1]).or_default().clone();

            possible_nodes = top_parent.intersection(&left_parent).copied().collect();
        }

        possible_nodes = possible_nodes.difference(&seen).copied().collect();

        let &node = possible_nodes
            .iter()
            .next()
            .expect("Expect at least a node");

        map[i][j] = node;
        seen.insert(node);

        if i < height - 1 {
            queue.push_back((i + 1, j));
        }
        if j < width - 1 {
            queue.push_back((i, j + 1));
        }
    }

    map
}
