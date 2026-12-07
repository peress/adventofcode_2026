use itertools::Itertools;
use std::collections::HashSet;

const EXERCISE_INPUT_DATA: &str = "[/3] [1->9] [oct] [*5] [2] [0->9] [3] [bksp] [*9]";

enum Instruction {
    Value(u32),            // [A]
    Multiply(u32),         // [*A]
    Divide(u32),           // [/A]
    Transform(char, char), // [A->B]
    Oct,                   // [oct]
    Bksp,                  // [bksp]
}

fn parse_instruction(token: &str) -> Result<Instruction, String> {
    let inner = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| format!("Missing brackets: {}", token))?;

    match inner {
        "oct" => Ok(Instruction::Oct),
        "bksp" => Ok(Instruction::Bksp),
        s if s.starts_with('*') => {
            let a = s[1..].parse::<u32>().map_err(|e| e.to_string())?;
            Ok(Instruction::Multiply(a))
        }
        s if s.starts_with('/') => {
            let a = s[1..].parse::<u32>().map_err(|e| e.to_string())?;
            Ok(Instruction::Divide(a))
        }
        s if s.contains("->") => {
            let (a_str, b_str) = s.split_once("->").unwrap();
            let a = a_str.parse::<char>().map_err(|e| e.to_string())?;
            let b = b_str.parse::<char>().map_err(|e| e.to_string())?;
            Ok(Instruction::Transform(a, b))
        }
        s => {
            let a = s.parse::<u32>().map_err(|e| e.to_string())?;
            Ok(Instruction::Value(a))
        }
    }
}

fn part_1(input_data: Option<&str>, max_button_presses: u32) -> u32 {
    let input_as_vec: Vec<&str> = input_data
        .unwrap_or_else(|| EXERCISE_INPUT_DATA)
        .split_whitespace()
        .collect();
    let mut combination_values: HashSet<u32> = HashSet::new();
    let mut sum: u32 = 0;

    let all_possible_combinations: Vec<Vec<&str>> = (0..=max_button_presses)
        .flat_map(|len| {
            itertools::repeat_n(input_as_vec.iter().copied(), len as usize)
                .multi_cartesian_product()
        })
        .collect();

    for combination in all_possible_combinations {
        for command in combination.iter().by_ref() {
            sum = process_instruction(parse_instruction(command).unwrap(), &mut sum);
        }
        combination_values.insert(sum);
        sum = 0;
    }
    combination_values.iter().sum()
}

fn part_2(input_data: Option<&str>) -> u32 {
    let input_as_vec: Vec<&str> = input_data
        .unwrap_or_else(|| EXERCISE_INPUT_DATA)
        .split_whitespace()
        .collect();
    let mut combination_values: HashSet<u32> = HashSet::new();
    let mut sum: u32 = 0;
    let mut temp_number: u32 = 0;

    let all_possible_combinations: Vec<Vec<&str>> = (0..=input_as_vec.len())
        .flat_map(|len| {
            itertools::repeat_n(input_as_vec.iter().copied(), len).multi_cartesian_product()
        })
        .collect();

    for combination in all_possible_combinations {
        for command in combination.iter().by_ref() {
            temp_number = process_instruction(parse_instruction(command).unwrap(), &mut sum);

            if temp_number > 10_000 {
                break;
            } else {
                sum = temp_number;
            }
        }
        combination_values.insert(sum);
        sum = 0;
    }
    combination_values.iter().sum()
}

fn process_instruction(instruction: Instruction, accumulator: &mut u32) -> u32 {
    match instruction {
        Instruction::Value(a) => (*accumulator * 10) + a,
        Instruction::Multiply(a) => *accumulator * a,
        Instruction::Divide(a) => *accumulator / a,
        Instruction::Transform(a, b) => accumulator
            .to_string()
            .replace(a, &b.to_string())
            .parse()
            .unwrap(),
        Instruction::Oct => format!("{:o}", *accumulator).parse().unwrap(),
        Instruction::Bksp => *accumulator / 10,
    }
}

#[cfg(test)]
mod tests {
    use crate::day_5::Instruction;

    const SMALL_TEST_INPUT_DATA_1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(None, 3), 17816);
    }

    #[test]
    fn part_1() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA_1), 3), 4268);
    }

    #[test]
    fn part_1_instr_value() {
        assert_eq!(super::process_instruction(Instruction::Value(1), &mut 0), 1);
    }

    #[test]
    fn part_1_instr_multiply() {
        assert_eq!(
            super::process_instruction(Instruction::Multiply(9), &mut 9),
            81
        );
    }

    #[test]
    fn part_1_instr_divide() {
        assert_eq!(
            super::process_instruction(Instruction::Divide(2), &mut 41),
            20
        );
    }

    #[test]
    fn part_1_instr_transform() {
        assert_eq!(
            super::process_instruction(Instruction::Transform('1', '9'), &mut 81),
            89
        );
    }

    #[test]
    fn part_1_instr_oct() {
        assert_eq!(super::process_instruction(Instruction::Oct, &mut 22), 26);
    }

    #[test]
    fn part_1_instr_bksp() {
        assert_eq!(super::process_instruction(Instruction::Bksp, &mut 22), 2);
    }

    // #[test]
    // fn part_2_big_input() {
    //     assert_eq!(super::part_2(None), 17816);
    // }
    //
    // #[test]
    // fn part_2() {
    //     assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_1)), 4268);
    // }
}
