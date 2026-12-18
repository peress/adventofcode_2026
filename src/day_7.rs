use std::collections::{HashMap, VecDeque};
use std::fs;

#[derive(Debug, Clone)]
enum Instruction<'a> {
    Between(&'a str, &'a str),
    At(i32, i32),
    From(i32, i32, &'a str),
    Expression(&'a str, &'a str),
}

trait VecDequeExt<T> {
    fn has_any<'a, I>(&self, nodes: I) -> bool
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>;
}

impl<T: PartialEq> VecDequeExt<T> for VecDeque<T> {
    fn has_any<'a, I>(&self, nodes: I) -> bool
    where
        T: 'a,
        I: IntoIterator<Item = &'a T>,
    {
        nodes.into_iter().any(|node| self.contains(node))
    }
}

impl<'a> Instruction<'a> {
    pub fn references_node(&self, node: &str) -> bool {
        match self {
            Instruction::From(_, _, left_node) => *left_node == node,
            Instruction::Between(left_node, right_node) => {
                *left_node == node || *right_node == node
            }
            _ => false,
        }
    }
}

fn part_1(input_path: &str, lookup_node: &str) -> (i32, i32) {
    let input = fs::read_to_string(input_path).unwrap();
    let mut map: HashMap<&str, Instruction> = HashMap::new();

    for input_line in input.lines() {
        let (node, reference) = input_line.split_once("is").unwrap();

        map.insert(node.trim(), get_instruction(reference.trim()));
    }
    find_coordinates(&mut map, lookup_node)
}

fn find_coordinates<'a>(
    map: &mut HashMap<&'a str, Instruction<'a>>,
    lookup_node: &'a str,
) -> (i32, i32) {
    let mut nodes_to_discover: VecDeque<&'a str> = VecDeque::from(vec![lookup_node]);

    while let Some(current_node) = nodes_to_discover.pop_front() {
        let (nodes_to_search, replacements): (Vec<&'a str>, Vec<(&'a str, Instruction<'a>)>) =
            match map.get(current_node) {
                Some(Instruction::From(current_node_x, current_node_y, right_node)) => {
                    if let Some(&Instruction::At(left_node_x, left_node_y)) = map.get(right_node) {
                        (
                            Vec::new(),
                            vec![(
                                current_node,
                                Instruction::At(
                                    current_node_x + left_node_x,
                                    current_node_y + left_node_y,
                                ),
                            )],
                        )
                    } else {
                        (vec![current_node, right_node], Vec::new())
                    }
                }
                Some(Instruction::Between(left_node, right_node)) => {
                    if let (
                        Some(&Instruction::At(left_node_x, left_node_y)),
                        Some(&Instruction::At(right_node_x, right_node_y)),
                    ) = (map.get(left_node), map.get(right_node))
                    {
                        (
                            Vec::new(),
                            vec![(
                                current_node,
                                Instruction::At(
                                    (right_node_x + left_node_x) / 2,
                                    (right_node_y + left_node_y) / 2,
                                ),
                            )],
                        )
                    } else {
                        (vec![current_node, left_node, right_node], Vec::new())
                    }
                }
                Some(Instruction::Expression(left_node, right_node)) => {
                    if let (
                        Some(&Instruction::At(left_node_x, left_node_y)),
                        Some(&Instruction::At(right_node_x, right_node_y)),
                    ) = (map.get(left_node), map.get(right_node))
                    {
                        (
                            Vec::new(),
                            vec![(
                                current_node,
                                Instruction::At(
                                    (2 * left_node_x) - right_node_x,
                                    (2 * left_node_y) - right_node_y,
                                ),
                            )],
                        )
                    } else {
                        (vec![current_node, left_node, right_node], Vec::new())
                    }
                }

                None => {
                    //node not in map keys. get nodes that have it in values
                    // deconstruct and add to queue and map
                    //i can panick if i'm processing a node that's already Instruction::At and values are different
                    let mut candidates: Vec<(&'a str, Instruction<'a>)> = map
                        .iter()
                        .filter(|(_, value)| value.references_node(current_node))
                        .filter_map(|(&node, value)| {
                            //return new instruction so that it can be later assigned to missing key
                            deconstruct_node(current_node, node, value)
                                .map(|instruction| (current_node, instruction))
                        })
                        .collect();

                    // candidates
                    // if there's an Instruction::From among the candidates, keep only that one
                    match candidates
                        .iter()
                        .position(|(_, instruction)| matches!(instruction, Instruction::From(..)))
                    {
                        Some(index) => (vec![current_node], vec![(candidates.swap_remove(index))]),
                        None => (vec![current_node], candidates),
                    }
                    // if candidates.len() < 2  {
                    //     (vec![current_node], candidates)
                    // }else {
                    //     (vec![current_node], Vec::new())
                    // }
                }

                _ => (Vec::new(), Vec::new()),
            };
        for (node, new_instruction) in replacements {
            map.insert(node, new_instruction);
        }

        push_nodes_to_discover(current_node, nodes_to_search, &mut nodes_to_discover, &map);

    }

    let Some(&Instruction::At(x, y)) = map.get(lookup_node) else {
        unreachable!("Expected `search` to resolve to Instruction::At");
    };
    (x, y)
}

fn push_nodes_to_discover<'a>(current_node: &'a str, nodes_to_search: Vec<&'a str>, nodes_to_discover: &mut VecDeque<&'a str>, map: &HashMap<&'a str, Instruction<'a>>) {
    nodes_to_search.iter().for_each(|node| {
        if nodes_to_discover.contains(node) {
            push_back_to_discover(node, nodes_to_discover);
            let nodes: Vec<&str> = map
                .iter()
                .filter(|(_, value)| value.references_node(current_node))
                .flat_map(|(&key, value)| match value {
                    Instruction::Between(left_node, right_node) => {
                        vec![key, left_node, right_node]
                    }
                    _ => {
                        vec![key]
                    }
                    Instruction::From(_, _, left_node) => {
                        vec![key, left_node]
                    }
                    Instruction::Expression(left_node, right_node) => {
                        vec![key, left_node, right_node]
                    }
                })
                .collect();

            decide_and_push_nodes_to_discover(&nodes, nodes_to_discover);
        } else {
            push_front_to_discover(node, nodes_to_discover);
        }
    })
}

fn decide_and_push_nodes_to_discover<'a>(nodes: &Vec<&'a str>, nodes_to_discover: &mut VecDeque<&'a str>) {
    nodes.iter().for_each(|candidate| {
        if nodes_to_discover.contains(candidate) {
        } else {
            nodes_to_discover.push_front(candidate);
        }
    });
}

fn push_front_to_discover<'a>(node: &'a str, nodes_to_discover: &mut VecDeque<&'a str>) {
    nodes_to_discover.push_front(node);
}

fn push_back_to_discover<'a>(node: &'a str, nodes_to_discover: &mut VecDeque<&'a str>) {
    nodes_to_discover.push_back(node);
}

fn deconstruct_node<'a>(
    current_node: &'a str,
    node: &'a str,
    instruction: &Instruction<'a>,
) -> Option<Instruction<'a>> {
    match instruction {
        Instruction::Between(left_node, right_node) => {
            //"PHP": Between("X", "FQKVDM", ), === PHP = (X + FQKVDM)/2
            // Xd = (2 * PHP) - FQKVDM
            if (current_node == *left_node) {
                Some(Instruction::Expression(node, right_node))
            } else {
                Some(Instruction::Expression(node, left_node))
            }
        }
        Instruction::From(x, y, right_node) => {
            // "RRV": From( -151, 213, "C", ),
            // C = +151,-213 RRV
            //"C": From( 151, -213, "RRV", ),
            Some(Instruction::From(-x, -y, node))
        }
        _ => None,
    }
}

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
            .map(|(x, y)| Instruction::Between(x.trim(), y.trim()))
            .unwrap(),
        from_string if from_string.contains("from") => {
            let (coordinates, node) = from_string.trim().split_once("from").unwrap();
            let (x, y): (i32, i32) = coordinates
                .trim()
                .split_once(",")
                .map(|(x, y)| (x.trim().parse().unwrap(), y.trim().parse().unwrap()))
                .unwrap();
            Instruction::From(x, y, node.trim())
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
        assert_eq!(
            super::part_1(SMALL_TEST_INPUT_DATA_1, "SHOVEL"),
            (10475, 11012)
        );
    }

    #[test]
    fn part_1_small_input() {
        assert_eq!(
            super::part_1(SMALL_TEST_INPUT_DATA_2, "SHOVEL"),
            (10185, 13797)
        );
    }

    #[test]
    fn part_2_big_input() {
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_1, "X"), (10475, 11012));
    }
}
// X PHP FQKVDM QHTF C

// "PHP": Between("X", "FQKVDM", ),
// "NNTJGB": Between("PHP", "CD", ),
// "FQKVDM": Between("QHTF", "C", ),
//
// PHP X FQKVDM
// PHP = (X + FQKVDM)/2
// Xd = (2 * PHP) - FQKVDM

// X
// X Xd
// X Xd PHP FQKVDM
// X Xd PHP QHTF C
// X Xd PHP QHTF C Cd
// X Xd PHP QHTF C FQKVDM QHTF
// X Xd PHP QHTF C FQKVDM QHTF TQMJ

//
// X
// X PHP
// X Xd PHP QHTF C
// X Xd PHP QHTF C Cd
// X Xd PHP QHTF C FQKVDM QHTF
// X Xd PHP QHTF C FQKVDM QHTF TQMJ

// // "RRV": From( -151, 213,"C", ),
// RRV = (-151+C.X , 213+ C.y)
// C = +151,-213 RRV
//
// // "FQKVDM": Between("QHTF", "C", ),
// FQKVDM =  (C + QHTF)/2
// C = (2 * FQKVDM) - QHTF

// "BFQJQK": Between("RRV","TQMJ",),

// if node is not in map keys, find node in values, deconstruct and add to queue and map
//i can panick if i'm processing a node that's already Instruction::At and values are different
