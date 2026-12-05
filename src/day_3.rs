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
        .map(|line| {
            line.unwrap()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<Vec<char>>()
        })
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
                squares.extend(find_squares(&matrix, Point { x, y }, &matrix_size));
            }
        }
    }

    squares.len()
}

fn find_squares(matrix: &Vec<Vec<char>>, up_left_point: Point, matrix_size: &usize) -> Vec<Square> {
    let mut squares: Vec<Square> = Vec::new();
    let mut x = up_left_point.x;
    let mut y = up_left_point.y;
    let mut square: Square;

    while x < *matrix_size && y < *matrix_size {
        x += 1;
        y += 1;

        square = Square {
            up_left: Point {
                x: up_left_point.x,
                y: up_left_point.y,
            },
            up_right: Point {
                x,
                y: up_left_point.y,
            },
            down_left: Point {
                x: up_left_point.x,
                y,
            },
            down_right: Point { x, y },
        };

        let corners = [
            &square.up_left,
            &square.down_left,
            &square.up_right,
            &square.down_right,
        ];

        if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#')) {
            squares.push(square);
        }
    }
    squares
}

fn find_squares_all_rotations(matrix: &Vec<Vec<char>>, up_left_point: Point, matrix_size: &usize) -> Vec<Square> {
    let mut squares: Vec<Square> = Vec::new();
    let mut x = up_left_point.x;
    let mut y = up_left_point.y;
    let mut square: Option<Square>;
    let mut corners: [&Point; 4];
    let mut square_size = 0;

    while square_size < *matrix_size {
        square_size += 1;

        square = (|| {
            Some(Square {
                up_left: Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                up_right: Point {
                    x: x.checked_add(square_size)?,
                    y: up_left_point.y,
                },
                down_left: Point {
                    x,
                    y: y.checked_add(square_size)?,
                },
                down_right: Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_add(square_size)?,
                },
            })
        })();

        if let Some(sq) = square {
            corners = [
                &sq.up_left,
                &sq.down_left,
                &sq.up_right,
                &sq.down_right,
            ];

            if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#'))
            {
                squares.push(sq);
            }
        }

        // square rotated
        square = (|| {
            Some(Square {
                up_left: Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                up_right: Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_sub(1)?,
                },
                down_left: Point {
                    x: x.checked_add(1)?,
                    y: y.checked_add(square_size)?,
                },
                down_right: Point {
                    x: x.checked_add(square_size).unwrap().checked_add(1)?,
                    y: y.checked_add(square_size).unwrap().checked_sub(1)?,
                },
            })
        })();

        if let Some(sq) = square {
            corners = [
                &sq.up_left,
                &sq.down_left,
                &sq.up_right,
                &sq.down_right,
            ];

            if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#'))
            {
                squares.push(sq);
            }
        }

        // diamond
        square = (|| {
            Some(Square {
                up_left: Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                up_right: Point {
                    x: x.checked_add(square_size)?,
                    y: square_size.checked_sub(y)?,
                },
                down_left: Point {
                    x: (square_size * 2).checked_add(x)?,
                    y,
                },
                down_right: Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_add(square_size)?,
                },
            })
        })();

        if let Some(sq) = square {
            corners = [
                &sq.up_left,
                &sq.down_left,
                &sq.up_right,
                &sq.down_right,
            ];

            if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#'))
            {
                squares.push(sq);
            }
        }

        // square rotated
            square = (|| {
                Some(Square {
                    up_left: Point {
                        x: up_left_point.x,
                        y: up_left_point.y,
                    },
                    up_right: Point {
                        x: x.checked_add(square_size)?,
                        y: y.checked_add(1)?,
                    },
                    down_left: Point {
                        x: x.checked_sub(1)?,
                        y: y.checked_add(square_size)?,
                    },
                    down_right: Point {
                        x: x.checked_add(square_size).unwrap().checked_sub(1)?,
                        y: y.checked_add(square_size).unwrap().checked_add(1)?,
                    },
                })
            })();

            if let Some(sq) = square {
                corners = [
                    &sq.up_left,
                    &sq.down_left,
                    &sq.up_right,
                    &sq.down_right,
                ];

                if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#'))
                {
                    squares.push(sq);
                }
    }
    }
    squares
}

pub fn part_2(input_path: Option<&str>) -> usize {
    let file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let reader = BufReader::new(file);

    let matrix = build_matrix(reader);
    let mut squares: Vec<Square> = Vec::new();

    let matrix_size: usize = matrix.len();

    for (y, row) in matrix.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            // println!("({x}, {y}): {cell}");
            if cell == &'#' {
                squares.extend(find_squares_all_rotations(&matrix, Point { x, y }, &matrix_size));
            }
        }
    }

    squares.len()
}

fn find_diamonds(
    matrix: &Vec<Vec<char>>,
    up_left_point: Point,
    matrix_size: &usize,
) -> Vec<Square> {
    let mut squares: Vec<Square> = Vec::new();
    let mut x = up_left_point.x;
    let mut y = up_left_point.y;
    let mut square_size = 0;

    while square_size < *matrix_size {
        square_size += 1;

        let square: Option<Square> = (|| {
            Some(Square {
                up_left: Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                up_right: Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_add(square_size)?,
                },
                down_left: Point {
                    x: x.checked_sub(square_size)?,
                    y: y.checked_add(square_size)?,
                },
                down_right: Point {
                    x: x,
                    y: y.checked_add(square_size)?.checked_add(square_size)?,
                },
            })
        })();

        if let Some(sq) = square
            && matches!(get(matrix, sq.up_left.x, sq.up_left.y), Some('#'))
            && matches!(get(matrix, sq.down_left.x, sq.down_left.y), Some('#'))
            && matches!(get(matrix, sq.up_right.x, sq.up_right.y), Some('#'))
            && matches!(get(matrix, sq.down_right.x, sq.down_right.y), Some('#'))
        {
            squares.push(sq);
        }
    }
    squares
}

// fn find_squares_incl_right(
//     matrix: &Vec<Vec<char>>,
//     up_left_point: Point,
//     matrix_size: &usize,
// ) -> Vec<Square> {
//     let mut squares: Vec<Square> = Vec::new();
//     let mut x = up_left_point.x;
//     let mut y = up_left_point.y;
//     let mut square_size = 0;
//
//     while square_size < *matrix_size {
//         square_size += 1;
//
//         let square: Option<Square> = (|| {
//             Some(Square {
//                 up_left: Point {
//                     x: up_left_point.x,
//                     y: up_left_point.y,
//                 },
//                 up_right: Point {
//                     x: x.checked_add(square_size)?,
//                     y: ? ? ?,
//                 },
//                 down_left: Point {
//                     x: x.checked_sub(square_size)?,
//                     y: y.checked_add(square_size)?,
//                 },
//                 down_right: Point {
//                     x: x,
//                     y: y.checked_add(square_size)?.checked_add(square_size)?,
//                 },
//             })
//         })();
//
//         if let Some(sq) = square
//             && matches!(get(matrix, sq.up_left.x, sq.up_left.y), Some('#'))
//             && matches!(get(matrix, sq.down_left.x, sq.down_left.y), Some('#'))
//             && matches!(get(matrix, sq.up_right.x, sq.up_right.y), Some('#'))
//             && matches!(get(matrix, sq.down_right.x, sq.down_right.y), Some('#'))
//         {
//             squares.push(sq);
//         }
//     }
//     squares
// }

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
    const SMALL_TEST_INPUT_DATA_18: &str = "tests/data/day_3/day3_input1_18.txt";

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

    #[rstest]
    // #[case(Some(SMALL_TEST_INPUT_DATA_1))]
    #[case(Some(SMALL_TEST_INPUT_DATA_11))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_12))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_18))]
    // #[case(Some(SMALL_TEST_INPUT_DATA_13))]
    fn part_2_cases_1_square(#[case] input: Option<&str>) {
        assert_eq!(super::part_2(input), 1);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_14))]
    #[case(Some(SMALL_TEST_INPUT_DATA_15))]
    fn part_2_cases_6_squares(#[case] input: Option<&str>) {
        assert_eq!(super::part_2(input), 6);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_16))]
    fn part_2_cases_5_squares(#[case] input: Option<&str>) {
        assert_eq!(super::part_2(input), 5);
    }

    #[test]
    fn part_2_cases_196_squares() {
        assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_17)), 196);
    }

    #[test]
    fn part_2_big_input() {
        assert_eq!(super::part_2(None), 298);
    }
}
