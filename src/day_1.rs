use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

const EXERCISE_INPUT_DATA: &str = "tests/data/day_1/day1.txt";

type CmpFn = fn(&(u32, u32), &(u32, u32)) -> Ordering;

pub fn part_1(input_path: Option<&str>) -> u32 {
    more_frequent(input_path, asc_cmp)
}

pub fn part_2(input_path: Option<&str>) -> u32 {
    more_frequent(input_path, desc_cmp)
}

pub fn more_frequent(input_path: Option<&str>, sort_fn: CmpFn) -> u32 {
    let file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let reader = BufReader::new(file);

    let mut scores: HashMap<u32, u32> = HashMap::new();

    for line in reader.lines() {
        *scores
            .entry(line.unwrap().parse::<u32>().unwrap())
            .or_insert(0) += 1;
    }

    let mut sorted: Vec<(u32, u32)> = scores.into_iter().collect();
    sorted.sort_by(|a, b| sort_fn(a, b));
    // dbg!(&sorted);
    sorted.iter().take(3).fold(1, |acc, x| acc * x.0)
}

fn desc_cmp(x: &(u32, u32), y: &(u32, u32)) -> Ordering {
    x.1.cmp(&y.1)
}

fn asc_cmp(x: &(u32, u32), y: &(u32, u32)) -> Ordering {
    y.1.cmp(&x.1)
}

#[cfg(test)]
mod tests {
    const SMALL_TEST_INPUT_DATA: &str = "tests/data/day_1/day1_smallInput.txt";

    #[test]
    fn part_1() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA)), 186276);
    }

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(None), 76923790);
    }

    #[test]
    fn part_2() {
        assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA)), 193050);
    }

    #[test]
    fn part_2_big_input() {
        assert_eq!(super::part_2(None), 117046800);
    }
}
