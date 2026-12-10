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
        if let Some(paths_option) = paths_to_all_nodes(&map, &node, &max_distance) {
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
        if node.len() > *cutoff_distance as usize {
            return None;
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

#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: u32,
    y: u32,
    id: Box<str>,
}

struct Anchor {
    coordinates: Point,
    goal_id: Box<str>,
    distance_to_goal_id: u32,
}

//some trilateration 2d algorithm
fn trilaterate(anchors: &[Anchor], target_goal_id: &str) -> Option<(f64, f64)> {
    // 1. Filter anchors matching the target goal_id
    let relevant: Vec<&Anchor> = anchors
        .iter()
        .filter(|a| &*a.goal_id == target_goal_id)
        .collect();

    if relevant.len() < 3 {
        return None;
    }

    // Use the first anchor as the reference point to linearize the circle equations
    let x1 = relevant[0].coordinates.x as f64;
    let y1 = relevant[0].coordinates.y as f64;
    let r1 = relevant[0].distance_to_goal_id as f64;

    // Accumulators for the 2x2 normal equations: (A^T * A) * [x, y]^T = A^T * b
    let mut ata_00 = 0.0;
    let mut ata_01 = 0.0;
    let mut ata_11 = 0.0;
    let mut atb_0 = 0.0;
    let mut atb_1 = 0.0;

    for anchor in &relevant[1..] {
        let xi = anchor.coordinates.x as f64;
        let yi = anchor.coordinates.y as f64;
        let ri = anchor.distance_to_goal_id as f64;

        // Linearized row: 2*(xi - x1)*x + 2*(yi - y1)*y = r1^2 - ri^2 - x1^2 + xi^2 - y1^2 + yi^2
        let a0 = 2.0 * (xi - x1);
        let a1 = 2.0 * (yi - y1);
        let b = (r1 * r1 - ri * ri) - (x1 * x1 - xi * xi) - (y1 * y1 - yi * yi);

        ata_00 += a0 * a0;
        ata_01 += a0 * a1;
        ata_11 += a1 * a1;
        atb_0 += a0 * b;
        atb_1 += a1 * b;
    }

    // 2. Solve the 2x2 linear system using Cramer's rule / determinant
    let det = ata_00 * ata_11 - ata_01 * ata_01;
    if det.abs() < 1e-9 {
        // Anchors are collinear (all lie on a single straight line)
        return None;
    }

    let x = (ata_11 * atb_0 - ata_01 * atb_1) / det;
    let y = (ata_00 * atb_1 - ata_01 * atb_0) / det;

    Some((x, y))
}

fn trilaterate_to_point(anchors: &[Anchor], target_goal_id: &str) -> Option<Point> {
    let (x, y) = trilaterate(anchors, target_goal_id)?;

    Some(Point {
        x: x.round().max(0.0) as u32,
        y: y.round().max(0.0) as u32,
        id: target_goal_id.into(),
    })
}

fn part_2(input_path: &str, anchor_points: Vec<Point>, lookup_id: &str) -> Point {
    let input = fs::read_to_string(input_path).unwrap();
    let mut map: HashMap<&str, HashSet<&str>> = HashMap::new();
    let anchor_ids: Vec<&Box<str>> = anchor_points.iter().map(|point| &point.id).collect();

    for input_line in input.lines() {
        let input_split = input_line.split_once('-').unwrap();

        for node in input_split.1.split(',') {
            map.entry(input_split.0).or_default().insert(node);
            map.entry(node).or_default().insert(input_split.0);
        }
    }

    let max_distance: u32 = u32::MAX;
    let mut anchors: Vec<Anchor> = Vec::new();

    for node in map.keys().filter(|node_id| anchor_ids.iter().any(|id| &***id == **node_id)) {
        if let Some(paths_option) = paths_to_all_nodes(&map, &node, &max_distance) {
            let lookup_id_in_path: Option<Vec<&str>> = paths_option.into_iter().find(|path| {
                let lookup_str = lookup_id.to_string();
                path.contains(&lookup_str.as_str())
            });

            if let Some(path) = lookup_id_in_path {
                let distance_to_lookup_id = path
                    .iter()
                    .position(|node| *node == lookup_id)
                    .unwrap();

                anchors.push(Anchor {
                    coordinates: anchor_points.iter().find(|anchor| &*anchor.id == *node).unwrap().clone(),
                    goal_id: Box::from(lookup_id.to_string()),
                    distance_to_goal_id: distance_to_lookup_id as u32,
                });

            }
        }
    }
    trilaterate_to_point(&anchors, &lookup_id).unwrap()
}

#[cfg(test)]
mod tests {
    use crate::day_6::{Anchor, Point};
    use rstest::rstest;
    use std::collections::HashMap;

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

    #[test]
    fn part_2_small_input() {
        let anchor_points = vec![
            Point {
                x: 11,
                y: 20,
                id: Box::<str>::from("1"),
            },
            Point {
                x: 10,
                y: 22,
                id: Box::<str>::from("2"),
            },
            Point {
                x: 12,
                y: 20,
                id: Box::<str>::from("3"),
            },
        ];
        let lookup_id = "7";
        assert_eq!(
            super::part_2(SMALL_TEST_INPUT_DATA_1, anchor_points, lookup_id),
            Point { x: 12, y: 22, id: Box::from(lookup_id) }
        );
    }

    #[test]
    fn part_2_big_input() {
        let anchor_points = vec![
            Point {
                x: 47,
                y: 30,
                id: Box::<str>::from("1"),
            },
            Point {
                x: 29,
                y: 59,
                id: Box::<str>::from("2"),
            },
            Point {
                x: 56,
                y: 35,
                id: Box::<str>::from("3"),
            },
        ];
        let lookup_id = "2026";
        assert_eq!(
            super::part_2(SMALL_TEST_INPUT_DATA_2, anchor_points, lookup_id),
            Point { x: 0, y: 0, id: Box::from(lookup_id) }
        );
    }
}
