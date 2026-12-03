use std::fs::File;
use std::io::{BufRead, BufReader};

struct Point {
    x: usize,
    y: usize,
}

struct Square {
    up_left: Point,
    up_right: Point,
    down_left: Point,
    down_right: Point,
}

const EXERCISE_INPUT_DATA: &str = "tests/data/day_3/day3.txt";

fn build_matrix(input: BufReader<File>) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.unwrap().chars().filter(|c| !c.is_whitespace()).collect::<Vec<char>>())
        .collect()
}

fn get(grid: &[Vec<char>], x: usize, y: usize) -> Option<&char> {
    grid.get(y)?.get(x)
}

pub fn part_1(input_path: Option<&str>) -> usize {
    let file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let reader = BufReader::new(file);

    let matrix = build_matrix(reader);
    let mut squares: Vec<Square> = Vec::new();

    let matrix_size: usize = matrix.len();

    for (y, row) in matrix.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            // println!("({x}, {y}): {cell}");
            if cell == &'#' {
                squares.extend(generate_squares(&matrix, Point {x, y }, &matrix_size));
            }
        }
    }

    squares.len()
}

fn generate_squares(matrix: &Vec<Vec<char>>, up_left_point: Point, matrix_size: &usize) -> Vec<Square> {
    let mut squares: Vec<Square> = Vec::new();
    let mut x = up_left_point.x;
    let mut y = up_left_point.y;
    let mut square: Square;

    while x < *matrix_size  && y < *matrix_size {
            x += 1;
            y += 1;

            square = Square {
                up_left: Point { x: up_left_point.x, y: up_left_point.y },
                up_right: Point { x, y: up_left_point.y },
                down_left: Point { x: up_left_point.x, y },
                down_right: Point { x, y },
            };

            if matches!(get(matrix, square.up_left.x, square.up_left.y), Some('#')) &&
                matches!(get(matrix, square.down_left.x, square.down_left.y), Some('#')) &&
                matches!(get(matrix, square.up_right.x, square.up_right.y), Some('#')) &&
                matches!(get(matrix, square.down_right.x, square.down_right.y), Some('#')) {
                squares.push(square);
            }
    }
    squares
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    const SMALL_TEST_INPUT_DATA_1: &str = "tests/data/day_3/day3_input1_1.txt";
    const SMALL_TEST_INPUT_DATA_2: &str = "tests/data/day_3/day3_input1_2.txt";
    const SMALL_TEST_INPUT_DATA_3: &str = "tests/data/day_3/day3_input1_3.txt";
    const SMALL_TEST_INPUT_DATA_4: &str = "tests/data/day_3/day3_input1_4.txt";
    const SMALL_TEST_INPUT_DATA_5: &str = "tests/data/day_3/day3_input1_5.txt";
    const SMALL_TEST_INPUT_DATA_6: &str = "tests/data/day_3/day3_input1_6.txt";
    const SMALL_TEST_INPUT_DATA_7: &str = "tests/data/day_3/day3_input1_7.txt";
    const SMALL_TEST_INPUT_DATA_8: &str = "tests/data/day_3/day3_input1_8.txt";
    const SMALL_TEST_INPUT_DATA_9: &str = "tests/data/day_3/day3_input1_9.txt";
    const SMALL_TEST_INPUT_DATA_10: &str = "tests/data/day_3/day3_input1_10.txt";
    const SMALL_TEST_INPUT_DATA_11: &str = "tests/data/day_3/day3_input1_11.txt";
    const SMALL_TEST_INPUT_DATA_12: &str = "tests/data/day_3/day3_input1_12.txt";
    const SMALL_TEST_INPUT_DATA_13: &str = "tests/data/day_3/day3_input1_13.txt";
    const SMALL_TEST_INPUT_DATA_14: &str = "tests/data/day_3/day3_input1_14.txt";
    const SMALL_TEST_INPUT_DATA_15: &str = "tests/data/day_3/day3_input1_15.txt";
    const SMALL_TEST_INPUT_DATA_16: &str = "tests/data/day_3/day3_input1_16.txt";
    const SMALL_TEST_INPUT_DATA_17: &str = "tests/data/day_3/day3_input1_17.txt";


    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_1))]
    #[case(Some(SMALL_TEST_INPUT_DATA_2))]
    #[case(Some(SMALL_TEST_INPUT_DATA_3))]
    #[case(Some(SMALL_TEST_INPUT_DATA_4))]
    fn part_1_cases_1_square(#[case] input: Option<&str>) {
        assert_eq!(super::part_1(input), 1);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_5))]
    #[case(Some(SMALL_TEST_INPUT_DATA_6))]
    #[case(Some(SMALL_TEST_INPUT_DATA_7))]
    #[case(Some(SMALL_TEST_INPUT_DATA_8))]
    fn part_1_cases_2_square(#[case] input: Option<&str>) {
        assert_eq!(super::part_1(input), 2);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_9))]
    fn part_1_cases_5_square(#[case] input: Option<&str>) {
        assert_eq!(super::part_1(input), 5);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_10))]
    fn part_1_cases_30_square(#[case] input: Option<&str>) {
        assert_eq!(super::part_1(input), 30);
    }

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(None), 298);
    }

    // #[rstest]
    // #[case(Some(SMALL_TEST_INPUT_DATA_1))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_11))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_12))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_13))]
    // fn part_2_cases_1_square(#[case] input: Option<&str>) {
    //     assert_eq!(super::part_2(input), 1);
    // }
    //
    // #[rstest]
    // #[case(Some(SMALL_TEST_INPUT_DATA_14))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_15))]
    // fn part_2_cases_6_squares(#[case] input: Option<&str>) {
    //     assert_eq!(super::part_2(input), 6);
    // }
    //
    // #[rstest]
    // #[case(Some(SMALL_TEST_INPUT_DATA_16))]
    // fn part_2_cases_5_squares(#[case] input: Option<&str>) {
    //     assert_eq!(super::part_2(input), 5);
    // }
    //
    // #[test]
    // fn part_2_cases_196_squares() {
    //     assert_eq!(super::part_2(None), 196);
    // }
    //
    // #[test]
    // fn part_2_big_input() {
    //     assert_eq!(super::part_2(None), 298);
    // }
}

