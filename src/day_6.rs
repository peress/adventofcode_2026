use std::cell::OnceCell;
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
            break;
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
    id: String,
}

#[derive(Debug)]
enum CornerLocation {
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl CornerLocation {
    const ALL: [CornerLocation; 4] = [
        CornerLocation::UpLeft,
        CornerLocation::UpRight,
        CornerLocation::DownLeft,
        CornerLocation::DownRight,
    ];
}

#[derive(Debug)]
struct Corner<'a> {
    id: &'a str,
    location: CornerLocation,
}

struct Node<'a> {
    id: &'a str,
    up: &'a str,
    down: &'a str,
    left: &'a str,
    right: &'a str,
}

struct Anchor {
    coordinates: Point,
    goal_id: String,
    distance_to_goal_id: u32,
}

const NO_VALUE: &'static str = ".";

fn part_2(input_path: &str, anchor_points: &mut Vec<Point>, lookup_id: &str) -> Point {
    let input = fs::read_to_string(input_path).unwrap();
    let mut map: HashMap<&str, HashSet<&str>> = HashMap::new();
    // let anchor_ids: Vec<&str> = anchor_points.iter().map(|point| point.id.as_str()).collect();

    for input_line in input.lines() {
        let input_split = input_line.split_once('-').unwrap();

        for node in input_split.1.split(',') {
            map.entry(input_split.0).or_default().insert(node);
            map.entry(node).or_default().insert(input_split.0);
        }
    }

    let corners = find_corners(&mut map);

    let square_size = map.len().isqrt() as u32; //41
    let mut matrix: Vec<Vec<&str>> =
        vec![vec![NO_VALUE; square_size as usize]; square_size as usize];

    // mark_corners_in_map(&corners, &mut matrix, square_size - 1);
    fill_frontier_nodes(&mut matrix, &map, &square_size, &corners);
    fill_nodes_in_rows(&mut matrix, &map, &square_size);

    let matrixes = generate_all_orientations(matrix);
    // for matrix in matrixes {
    //     for row in &matrix {
    //         println!("{:?}", row);
    //     }
    //     println!("-----------");
    // }

    // matrixes.iter().filter_map(|matrix| {
    //
    // });
    let mut distances: OnceCell<(u32, u32, Vec<Vec<&str>>)> = OnceCell::new();

    for matrix in matrixes {
        let anchor_point_positions: Vec<Point> = matrix
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                anchor_points.iter().filter_map(move |anchor_point| {
                    row.iter()
                        .position(|&cell| cell == anchor_point.id)
                        .map(|x| Point {
                            x: x as u32,
                            y: y as u32,
                            id: anchor_point.id.clone(),
                        })
                })
            })
            .collect();

        let anchor_point_distances: Vec<(u32, u32)> = anchor_point_positions
            .iter()
            .map(|anchor_point| {
                let know_anchor_point = anchor_points
                    .iter()
                    .find(|know_anchor_point| know_anchor_point.id == anchor_point.id)
                    .unwrap();
                (
                    anchor_point.x.abs_diff(know_anchor_point.x),
                    anchor_point.y.abs_diff(know_anchor_point.y),
                )
            })
            .collect();

        if let Ok(distance) = anchor_point_distances.iter().copied().all_equal_value() {
            distances = OnceCell::from((distance.0, distance.1, matrix));
        }
    }

     distances.get().unwrap().2
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
                row.iter()
                    .position(|&cell| cell == lookup_id)
                    .map(|x| Point {
                        x: x as u32  + distances.get().unwrap().0,
                        y: y as u32 + distances.get().unwrap().1 ,
                        id: lookup_id.to_string(),
                    })
        }).unwrap()

}

fn rotate_90<'a>(matrix: &[Vec<&'a str>]) -> Vec<Vec<&'a str>> {
    let n = matrix.len();
    (0..n)
        .map(|col| (0..n).rev().map(|row| matrix[row][col]).collect())
        .collect()
}

fn flip_horizontal<'a>(matrix: &[Vec<&'a str>]) -> Vec<Vec<&'a str>> {
    matrix
        .iter()
        .map(|row| row.iter().rev().copied().collect())
        .collect()
}

fn generate_all_orientations<'a>(matrix: Vec<Vec<&'a str>>) -> Vec<Vec<Vec<&'a str>>> {
    let mut results = Vec::with_capacity(8);

    // 1. Original + 3 clockwise 90° rotations:
    //    AB -> CA -> DC -> BD
    //    CD    DB    BA    AC
    let mut current = matrix;
    for _ in 0..4 {
        let next = rotate_90(&current);
        results.push(current);
        current = next;
    }

    // 2. Horizontal flip + 3 clockwise 90° rotations:
    //    BA -> DB -> CD -> AC
    //    DC    CA    AB    BD
    current = flip_horizontal(&results[0]);
    for _ in 0..4 {
        let next = rotate_90(&current);
        results.push(current);
        current = next;
    }

    results
}

fn fill_nodes_in_rows<'a>(
    matrix: &mut Vec<Vec<&'a str>>,
    map: &HashMap<&str, HashSet<&'a str>>,
    matrix_size: &u32,
) {
    let matrix_usize = (*matrix_size - 1) as usize;

    for row in matrix.iter_mut() {
        if (row[1] == NO_VALUE) {
            let mut path = paths_to_all_nodes(&map, row[0], &u32::MAX)
                .unwrap()
                .into_iter()
                .filter(|path| path.contains(&row[matrix_usize]))
                .map(|mut path| {
                    if let Some(idx) = path.iter().position(|&node| node == row[matrix_usize]) {
                        path.truncate(idx + 1);
                    }
                    path
                })
                .find(|path| path.len() == *matrix_size as usize)
                .unwrap();

            for (&node, cell) in path.iter().zip(row.iter_mut()) {
                *cell = node;
            }
        }
    }
}

fn fill_frontier_nodes<'a>(
    matrix: &mut Vec<Vec<&'a str>>,
    map: &HashMap<&str, HashSet<&'a str>>,
    matrix_size: &u32,
    corners: &Vec<&'a str>,
) {
    matrix[0][0] = corners[0];
    let mut paths_in_edges = paths_to_all_nodes(&map, matrix[0][0], matrix_size).unwrap();
    let bottom_right_node: &str = corners
        .iter()
        .find(|corner| !paths_in_edges.iter().flatten().contains(corner))
        .unwrap();
    let matrix_usize = (*matrix_size - 1) as usize;
    matrix[matrix_usize][matrix_usize] = bottom_right_node;
    paths_in_edges.extend(paths_to_all_nodes(&map, bottom_right_node, matrix_size).unwrap());
    // dbg!(&paths_in_edges);

    paths_in_edges.into_iter().for_each(|path| {
        match (path[0]) {
            (origin) if origin == matrix[0][0] && matrix[0][1] == NO_VALUE => {
                //Top-Left to Top-Right
                for node_enumerated in path.iter().enumerate() {
                    matrix[0][node_enumerated.0] = node_enumerated.1;
                }
            }
            (origin) if origin == matrix[0][0] && matrix[1][0] == NO_VALUE => {
                //Top-Left to Bottom-Left
                for node_enumerated in path.iter().enumerate() {
                    matrix[node_enumerated.0][0] = node_enumerated.1;
                }
            }
            (origin)
                if origin == matrix[matrix_usize][matrix_usize]
                    && matrix[matrix_usize][matrix_usize - 1] == NO_VALUE =>
            {
                //Bottom-Right to Top-Right
                for node_enumerated in path.iter().enumerate() {
                    matrix[matrix_usize][matrix_usize - node_enumerated.0] = node_enumerated.1;
                }
            }
            (origin)
                if origin == matrix[matrix_usize][matrix_usize]
                    && matrix[matrix_usize - 1][matrix_usize] == NO_VALUE =>
            {
                //Bottom-Right to Bottom-Left
                for node_enumerated in path.iter().enumerate() {
                    matrix[matrix_usize - node_enumerated.0][matrix_usize] = node_enumerated.1;
                }
            }
            _ => {
                panic!()
            }
        }
    })
}

fn get_nodes_to_connect<'a>(
    node: &str,
    map_connections: &'a HashMap<&str, HashSet<&'a str>>,
) -> &'a HashSet<&'a str> {
    map_connections.get(node).unwrap()
}

fn get_node_in_matrix<'a, 'b>(
    x: usize,
    y: usize,
    matrix: &'b [Vec<&'a str>],
) -> Option<&'b &'a str> {
    matrix.get(y)?.get(x)
}

fn mark_corners_in_map<'a>(
    corners: &Vec<Corner<'a>>,
    matrix: &mut Vec<Vec<&'a str>>,
    square_size: u32,
) {
    for corner in corners {
        match corner.location {
            CornerLocation::UpLeft => matrix[0][0] = &*corner.id,
            CornerLocation::UpRight => matrix[square_size as usize][0] = &*corner.id,
            CornerLocation::DownLeft => matrix[0][square_size as usize] = &*corner.id,
            CornerLocation::DownRight => {
                matrix[square_size as usize][square_size as usize] = &*corner.id
            }
        }
    }
}

fn find_corners<'a>(map: &mut HashMap<&'a str, HashSet<&str>>) -> Vec<&'a str> {
    let least_connections = map.values().map(|set| set.len()).min().unwrap();

    map.iter()
        .filter(|(_, set)| set.len() == least_connections)
        .map(|(&k, _)| k) // Dereferences &&'a str -> &'a str
        .collect()

    // CornerLocation::ALL
    //     .into_iter()
    //     .zip(least_connected_nodes.iter().map(|s| **s))
    //     .map(|pair| Corner {
    //         id: pair.1,
    //         location: pair.0,
    //     })
    //     .collect()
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
        let mut anchor_points = vec![
            Point {
                x: 11,
                y: 20,
                id: "1".parse().unwrap(),
            },
            Point {
                x: 10,
                y: 22,
                id: "2".parse().unwrap(),
            },
            Point {
                x: 12,
                y: 20,
                id: "3".parse().unwrap(),
            },
        ];
        let lookup_id = String::from("7");
        assert_eq!(
            super::part_2(
                SMALL_TEST_INPUT_DATA_1,
                &mut anchor_points,
                lookup_id.as_str()
            ),
            Point {
                x: 12,
                y: 22,
                id: lookup_id
            }
        );
    }

    #[test]
    fn part_2_big_input() {
        let mut anchor_points = vec![
            Point {
                x: 47,
                y: 30,
                id: String::from("1"),
            },
            Point {
                x: 29,
                y: 59,
                id: String::from("2"),
            },
            Point {
                x: 56,
                y: 35,
                id: String::from("3"),
            },
        ];
        let lookup_id = String::from("2026");
        assert_eq!(
            super::part_2(
                SMALL_TEST_INPUT_DATA_2,
                &mut anchor_points,
                lookup_id.as_str()
            ),
            Point {
                x: 43,
                y: 36,
                id: lookup_id
            }
        );
    }
}
