use std::cmp::{max, min};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

const EXERCISE_INPUT_DATA: &str = "tests/data/day_4/day_4_part_1.txt";

pub fn part_1(input_path: Option<&str>) -> u32 {
    let file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let reader = BufReader::new(file);
    let mut total_instructions = 0;

    for barcode in reader.lines() {
        total_instructions += discover_instructions(barcode.unwrap().as_str());
    }

    total_instructions
}

fn discover_instructions(barcode: &str) -> u32 {
    let mut distinct_chars = max(
        1,
        barcode
            .chars()
            .filter(|char| char != &'?')
            .collect::<HashSet<_>>()
            .len(),
    );

    while distinct_chars < barcode.len() && !analyse_barcode(barcode, &distinct_chars) {
        distinct_chars += 1;
    }

    distinct_chars as u32
}

fn analyse_barcode(barcode: &str, chunk_size: &usize) -> bool {
    let chars_as_vec: Vec<char> = barcode.chars().collect();
    let mut barcode_as_chunks = chars_as_vec.chunks(*chunk_size);
    let mut aux: Vec<char> = Vec::with_capacity(*chunk_size);
    let mut cycles = 0;

    for chunk in barcode_as_chunks.by_ref() {
        for char in chunk.iter() {
            if (aux.get(cycles).is_none()) {
                aux.insert(cycles, *char)
            } else {
                let char_at_position = aux.get(cycles).unwrap();
                // replace ? by specific char
                if char_at_position == &'?' && *char != '?' {
                    aux[cycles] = *char
                } else {
                    if !(*char_at_position == *char || *char == '?' || char_at_position == &'?') {
                        return false;
                    }
                }
            }

            cycles += 1;
        }
        cycles = 0;
    }
    true
}

pub fn part_2(input_path: Option<&str>) -> u32 {
    let mut file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let mut content = String::new();
    file.read_to_string(&mut content);

    discover_instructions(    &content.replace('\n', ""))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    const SMALL_TEST_INPUT_DATA_1: &str = "rgbrgbrgbr";
    const SMALL_TEST_INPUT_DATA_2: &str = "?rv";
    const SMALL_TEST_INPUT_DATA_3: &str = "o??v???y";
    const SMALL_TEST_INPUT_DATA_4: &str = "??bg?v??";
    const SMALL_TEST_INPUT_DATA_5: &str = "??b?????";
    const SMALL_TEST_INPUT_DATA_6: &str = "???";
    const SMALL_TEST_INPUT_DATA_7: &str = "rrrrrrrb";
    const SMALL_TEST_INPUT_DATA_8: &str = "??oyo??v";
    const SMALL_TEST_INPUT_DATA_9: &str = "??v?gg??";
    const SMALL_TEST_INPUT_DATA_10: &str = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(None), 7874);
    }

    #[test]
    fn part_1_instr_3() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_1), 3);
    }

    #[test]
    fn part_1_instr_2() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_2), 2);
    }

    #[test]
    fn part_1_instr_5() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_3), 5);
    }

    #[test]
    fn part_1_instr_6() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_8), 6);
    }

    #[rstest]
    #[case(SMALL_TEST_INPUT_DATA_9)]
    #[case(SMALL_TEST_INPUT_DATA_4)]
    fn part_1_instr_4(#[case] input: &str) {
        assert_eq!(super::discover_instructions(input), 4);
    }

    #[test]
    fn part_1_instr_8() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_7), 8);
    }

    #[rstest]
    #[case(SMALL_TEST_INPUT_DATA_5)]
    #[case(SMALL_TEST_INPUT_DATA_6)]
    fn part_1_instr_1(#[case] input: &str) {
        assert_eq!(super::discover_instructions(input), 1);
    }

    #[test]
    fn part_2_big_input() {
        assert_eq!(super::part_2(None), 1772);
    }

    #[test]
    fn part_2_instr_16() {
        assert_eq!(super::discover_instructions(SMALL_TEST_INPUT_DATA_10), 16);
    }
}
