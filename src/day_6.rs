use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::fs::set_times_nofollow;

fn part_1(input_path: &str) -> u32 {
    let input = fs::read_to_string(input_path).unwrap();
    let mut map: HashMap<&str, HashSet<&str>> = HashMap::new();

    for input_line in input.lines() {
        let input_split = input_line.split_once('-').unwrap();

        for node in input_split.1.split(',') {
            map.entry(input_split.0).or_default().insert(node);
            map.entry(node).or_default().insert(input_split.0);
        }
    }

    let most_connected_nr = map.values().map(|set| set.len()).max().unwrap();
    // dbg!(&most_connected_nr);

    let most_connected_nodes: Vec<(&&str)> = map
        .iter()
        .filter(|(_, set)| set.len() == most_connected_nr)
        .map(|x| x.0)
        .collect();
    // dbg!(&most_connected_nodes);

    if most_connected_nodes.len() == 1 {
        return most_connected_nodes[0].parse::<u32>().unwrap();
    }

    let most_connected_nodes_combinations: Vec<((&str, &str), u32)> = most_connected_nodes
        // let most_connected_nodes_combinations: Vec<(&str, &str)> = most_connected_nodes
        .iter()
        .enumerate()
        .flat_map(|(i, &&k1)| {
            // Inner iterator starts at i + 1 (starts at 1 on the first pass, 2 on the second, etc.)
            most_connected_nodes
                .iter()
                .skip(i + 1)
                .map(move |&&k2| (k1, k2))
        }) //all paths between most connected nodes
        .map(|pair| {
            (
                pair,
                shortest_distance_between_two_nodes(&map, &most_connected_nodes, &pair.0, &pair.1),
            )
        })
        .collect();

    // most centered node is the one who gets fewer distinct values for shorter distances between nodes

    // dbg!(&most_connected_nodes_combinations);

most_connected_nodes
        .iter()
        .map(|most_connected_node| {
            (
                most_connected_node,
                most_connected_nodes_combinations
                    .iter()
                    .filter(|path| {
                        ***most_connected_node == *path.0.0 || ***most_connected_node == *path.0.1
                    })
                    .map(|(_, dist)| *dist)
                    .collect::<HashSet<u32>>()
                    .len() as u32
            )
        })
        .reduce(|a, b| if a.1 > b.1 { b } else { a })
        .map(|node | (***node.0).parse::<u32>().unwrap()).unwrap()

}

fn shortest_distance_between_two_nodes(
    map: &HashMap<&str, HashSet<&str>>,
    most_connected_nodes: &Vec<(&&str)>,
    node_a: &&str,
    node_b: &&str,
) -> u32 {
    let mut paths: VecDeque<Vec<&&str>> = VecDeque::from([vec![node_a]]);

    while let Some(node) = paths.pop_front() {
        let current_node = node.last().unwrap();
        if current_node == &node_b {
            return (node.len() - 1) as u32;
        } else {
            let adjacent_most_connected_node_not_visited: Vec<_> = map
                .get(*current_node)
                .unwrap()
                .iter()
                .filter(|possible_node| {
                    most_connected_nodes.contains(possible_node) && !node.contains(possible_node)
                })
                .collect();

            for adjacent_node in adjacent_most_connected_node_not_visited {
                let mut next_path = node.clone();
                next_path.push(adjacent_node);
                paths.push_back(next_path);
            }
        }
    }
    0_32 // impossible case
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    const SMALL_TEST_INPUT_DATA_1: &str = "tests/data/day_6/day_6_small_input.txt";
    const SMALL_TEST_INPUT_DATA_2: &str = "tests/data/day_6/day_6_big_input.txt";
    const SMALL_TEST_INPUT_DATA_3: &str = "tests/data/day_6/day_6_small_input_1.txt";
    const SMALL_TEST_INPUT_DATA_4: &str = "tests/data/day_6/day_6_small_input_2.txt";
    const SMALL_TEST_INPUT_DATA_5: &str = "tests/data/day_6/day_6_small_input_3.txt";

    #[rstest]
    #[case(SMALL_TEST_INPUT_DATA_1)]
    #[case(SMALL_TEST_INPUT_DATA_3)]
    #[case(SMALL_TEST_INPUT_DATA_4)]
    #[case(SMALL_TEST_INPUT_DATA_5)]
    fn part_1_small_input(#[case] input: &str) {
        assert_eq!(super::part_1(input), 6);
    }

    #[test]
    fn part_1_big_input() {
        // too high 909
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_2), 909);
    }
}
