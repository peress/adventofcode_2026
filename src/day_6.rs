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

    let mut max_distance: u32 = u32::MAX;
    let mut node_at_center: u32 = 0;

    for node in map.keys() {
        if let Some(paths_option) =  paths_to_all_nodes(&map, &node, &max_distance){
            let summed_distance = paths_option
            .into_iter()
            .map(|path| (path.len() - 1) as u32)
            .max();

        if let Some(distance) = summed_distance
            && distance < max_distance
        {
            max_distance = distance;
            node_at_center = (**node).parse::<u32>().unwrap();
        }
        }
    }

    node_at_center
}

fn paths_to_all_nodes<'a>(
    map: &HashMap<&str, HashSet<&'a str>>,
    node_a: &'a str,
    cutoff_distance: &u32,
) -> Option<Vec<Vec<&'a str>>> {
    let mut paths_to_explore: VecDeque<Vec<&str>> = VecDeque::from([vec![node_a]]);
    let mut final_paths: Vec<Vec<&str>> = Vec::new();
    let mut visited_nodes: HashSet<&str> = HashSet::from([node_a]);

    while let Some(node) = paths_to_explore.pop_front() {
        if node.len() > *cutoff_distance as usize{
            return None
        }
        let adjacent_nodes: Vec<&&str> = map
            .get(*node.last().unwrap())
            .unwrap()
            .iter()
            .filter(|possible_node| !visited_nodes.contains(*possible_node))
            .collect();

        if adjacent_nodes.is_empty() {
            final_paths.push(node)
        } else {
            for adjacent_node in adjacent_nodes {
                let mut next_path = node.clone();
                next_path.push(adjacent_node);
                paths_to_explore.push_back(next_path);
                visited_nodes.insert(adjacent_node);
            }
        }
    }
    Some(final_paths)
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
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_2), 827);
    }
}
