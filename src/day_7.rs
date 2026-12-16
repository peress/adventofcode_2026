use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::str::Split;

#[derive(Debug, Clone)]
enum Instruction {
    Between(String, String), //todo consider &str ??
    At(i32, i32),
    From(i32, i32, String),
}

fn part_1(input_path: &str, lookup_node: &str) -> (i32, i32) {
    let input = fs::read_to_string(input_path).unwrap();
    let mut map: HashMap<&str, Instruction> = HashMap::new();

    for input_line in input.lines() {
        let (node, reference) = input_line.split_once("is").unwrap();

        map.insert(node.trim(), get_instruction(reference.trim()));
    }
    // dbg!(&map);

    find_coordinates(&mut map, lookup_node)
}

fn find_coordinates(map: &mut HashMap<&str, Instruction>, search: &str) -> (i32, i32) {
    let mut nodes_to_discover: VecDeque<&str> = VecDeque::from(vec![search]);

    while let Some(current_node) = nodes_to_discover.pop_front() {
        let replacement = match map.get(current_node).unwrap() {
            Instruction::From(current_node_x, current_node_y, right_node) => {
                if let Some(&Instruction::At(left_node_x, left_node_y)) =
                    map.get(right_node.as_str())
                {
                    Some(Instruction::At(
                        current_node_x + left_node_x,
                        current_node_y + left_node_y,
                    ))
                } else {
                    let (&forward_key, _) = map.get_key_value(right_node.as_str()).unwrap();
                    nodes_to_discover.push_front(current_node);
                    nodes_to_discover.push_front(forward_key);
                    None
                }
            }
            Instruction::Between(left_node, right_node) => {
                if let (Some(&Instruction::At(left_node_x, left_node_y)), Some(&Instruction::At(right_node_x, right_node_y)) ) =
                    ( map.get(left_node.as_str()), map.get(right_node.as_str()))
                {
                    Some(Instruction::At(
                        (right_node_x + left_node_x) /2,
                        (right_node_y + left_node_y) /2,
                    ))
                } else {
                    let (&left_forward_key, _) = map.get_key_value(left_node.as_str()).unwrap();
                    let (&right_forward_key, _) = map.get_key_value(right_node.as_str()).unwrap();
                    nodes_to_discover.push_front(current_node);
                    nodes_to_discover.push_front(left_forward_key);
                    nodes_to_discover.push_front(right_forward_key);
                    None
                }
            }
            _ => None,
        };
        if let Some(new_instruction) = replacement {
            *map.get_mut(current_node).unwrap() = new_instruction;
        }
    }

    let Some(&Instruction::At(x, y)) = map.get(search) else {
        unreachable!("Expected `search` to resolve to Instruction::At");
    };
    (x, y)
}
//         }
//         Instruction::Between(left_node, right_node) => {
//             // if let Instruction::At(left_node_x, left_node_y) = map.get(left_node.as_str()).unwrap() {
//                 //                     // left_node is final
//                 //
//                 //                 }
//                 //                     if let Instruction::At(right_node_x, right_node_y) = map.get(right_node.as_str()).unwrap() {
//                 //                         // left_node and right_node are final
//                 //                     }
//                 //                 }
//         }
//         _ => {}
//     }
// }

//     Instruction::Between(left_node, right_node) => {
//                 if let Instruction::At(left_node_x, left_node_y) = map.get(left_node.as_str()).unwrap() {
//                     // left_node is final
//
//                 }
//                     if let Instruction::At(right_node_x, right_node_y) = map.get(right_node.as_str()).unwrap() {
//                         // left_node and right_node are final
//                     }
//                 }
//
//             }
//             match forward_instruction {
//                 Instruction::At(x, y) => {
//                 map.insert(
//                 current_node,
//                 Instruction::At(
//                 (x as i32 + current_node_x) as u32,
//                 (y as i32 + current_node_y) as u32,
//                 ),
//                 );
//                 }
//                 _ => {
//                 let ( & next_key, _) =
//                 map.get_key_value(from_forward_node.as_str()).unwrap();
//                 nodes_to_discover.push_front(next_key);
//                 }
//             }
//         }
//         Instruction::From(current_node_x, current_node_y, forward_node) => {
//             let forward_instruction = map.get(forward_node.as_str()).unwrap().clone();
//             match forward_instruction {
//                 Instruction::At(x, y) => {
//                     map.insert(
//                         current_node,
//                         Instruction::At(
//                             (x as i32 + current_node_x) as u32,
//                             (y as i32 + current_node_y) as u32,
//                         ),
//                     );
//                 }
//                 Instruction::From(x, y, from_forward_node) => {
//                     let forward_instruction =
//                         map.get(from_forward_node.as_str()).unwrap().clone();
//                     match forward_instruction {
//                         Instruction::At(x, y) => {
//                             map.insert(
//                                 current_node,
//                                 Instruction::At(
//                                     (x as i32 + current_node_x) as u32,
//                                     (y as i32 + current_node_y) as u32,
//                                 ),
//                             );
//                         }
//                         _ => {
//                             let (&next_key, _) =
//                                 map.get_key_value(from_forward_node.as_str()).unwrap();
//                             nodes_to_discover.push_front(next_key);
//                         }
//                     }
//                 }
//                 Instruction::Between(node_a, node_b) => {
//                     let (&next_key, _) = map.get_key_value(node_a.as_str()).unwrap();
//                     nodes_to_discover.push_front(next_key);
//                     let (&next_key, _) = map.get_key_value(node_b.as_str()).unwrap();
//                     nodes_to_discover.push_front(next_key);
//                 }
//             }
//         }
//         _ => {}
//     }
// }
// (1, 2)
// }
// SHOVEL
// F C
// F
fn get_instruction(instruction: &str) -> Instruction {
    match instruction {
        at_string if at_string.contains("at") => at_string
            .trim()
            .split_once("at")
            .unwrap()
            .1
            .split_once(',')
            .map(|(x, y)| Instruction::At(x.trim().parse().unwrap(), y.trim().parse().unwrap()))
            .unwrap(),
        between_string if between_string.contains("between") => between_string
            .trim()
            .split_once("between")
            .unwrap()
            .1
            .split_once("and")
            .map(|(x, y)| {
                Instruction::Between(x.trim().parse().unwrap(), y.trim().parse().unwrap())
            })
            .unwrap(),
        from_string if from_string.contains("from") => {
            let (coordinates, node) = from_string.trim().split_once("from").unwrap();
            let (x, y): (i32, i32) = coordinates
                .trim()
                .split_once(",")
                .map(|(x, y)| (x.trim().parse().unwrap(), y.trim().parse().unwrap()))
                .unwrap();
            Instruction::From(x, y, node.trim().parse().unwrap())
        }
        _ => {
            panic!()
        }
    }
}

#[cfg(test)]
mod tests {
    const SMALL_TEST_INPUT_DATA_1: &str = "tests/data/day_7/day_7_big_input.txt";
    const SMALL_TEST_INPUT_DATA_2: &str = "tests/data/day_7/day_7_small_input.txt";

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_1, "SHOVEL"), (10475, 11012));
    }

    #[test]
    fn part_1_small_input() {
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_2, "SHOVEL"), (10185, 13797));
    }

}
