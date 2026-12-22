use itertools::Itertools;
use std::fs;

fn part_1(input_data: &str) -> String {
    let input = fs::read_to_string(input_data).unwrap();
    let input_lines: Vec<&str> = input.lines().collect();

    let password_start: usize = input_lines[1]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();
    let password_length: usize = input_lines[2]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();
    let password_end: usize = password_start + password_length;

    let mut seed = String::with_capacity(2 * password_length);
       input_lines[0]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .chars().for_each(|char| {seed.push(char)});

    let mut iteration_nr: u32 = 1;

    while password_end > seed.len() {
        let substring : &str = &seed[(iteration_nr - 1) as usize..(iteration_nr + iteration_nr -1 ) as usize].to_string();

        substring.chars()
            .rev()
            .into_iter()
            .for_each(|char| seed.push(char));

        iteration_nr += 1;
    }

    String::from(get_password(&seed, password_start, password_end).unwrap())
}

fn get_password(seed: &String, password_start: usize, password_end: usize) -> Option<&str> {
    seed.get((password_start -1 )..(password_end)-1 )
}

fn part_2(input_data: &str) -> String {
    let input = fs::read_to_string(input_data).unwrap();
    let input_lines: Vec<&str> = input.lines().collect();

    let password_start: usize = input_lines[1]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();
    let password_length: usize = input_lines[2]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .parse()
        .unwrap();
    let password_end: usize = password_start + password_length;

    let mut seed = String::with_capacity(2 * password_length);
    // String::from("adasd")
    input_lines[0]
        .split_once(':')
        .unwrap()
        .1
        .trim()
        .chars().for_each(|char| {seed.push(char)});

    let mut iteration_nr: u32 = 1;

    while password_end > seed.len() {
        let substring : &str = &seed[(iteration_nr - 1) as usize..(iteration_nr + iteration_nr -1 ) as usize].to_string();

        substring.chars()
            .rev()
            .into_iter()
            .for_each(|char| seed.push(char));

        iteration_nr += 1;
    }

    String::from(get_password(&seed, password_start, password_end).unwrap())
}

#[cfg(test)]
mod tests {
    const SMALL_TEST_INPUT_DATA_1: &str = "tests/data/day_8/day_8_big_input.txt";
    const SMALL_TEST_INPUT_DATA_2: &str = "tests/data/day_8/day_8_small_input.txt";
    const SMALL_TEST_INPUT_DATA_3: &str = "tests/data/day_8/day_8_big_input_part_2.txt";
    const SMALL_TEST_INPUT_DATA_4: &str = "tests/data/day_8/day_8_small_input_part_2.txt";

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_1), "gvcnrpvcfwrngvcn");
    }

    #[test]
    fn part_1_small_input() {
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_2), "dceacbed");
    }

    // #[test]
    // fn part_2_big_input() {
    //     assert_eq!(super::part_2(SMALL_TEST_INPUT_DATA_3), "edebcaac");
    // }
    //
    // #[test]
    // fn part_2_small_input() {
    //     assert_eq!(super::part_2(SMALL_TEST_INPUT_DATA_4), "edebcaac");
    // }


}

