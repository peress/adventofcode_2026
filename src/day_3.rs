use std::collections::HashSet;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader};

#[derive(PartialEq, Eq, Hash, Ord, PartialOrd, Debug)]
struct Point {
    x: usize,
    y: usize,
}

#[derive(Eq, Debug)]
struct Square {
    up_left: Point,
    up_right: Point,
    down_left: Point,
    down_right: Point,
}

impl Square {
    fn corners(&self) -> [&Point; 4] {
        [
            &self.up_left,
            &self.up_right,
            &self.down_right,
            &self.down_left,
        ]
    }
    fn sorted(&self) -> [&Point; 4] {
        let mut c = self.corners();
        c.sort();
        c
    }

    fn square_dist(point: &Point, another_point: &Point) -> usize {
        let dx = another_point.x.abs_diff(point.x);
        let dy = another_point.y.abs_diff(point.y);
        dx * dx + dy * dy
    }

    fn is_square(up_left: &Point, up_right: &Point, down_left: &Point, down_right: &Point) -> bool {
        let mut d = [
            Self::square_dist(up_left, up_right),
            Self::square_dist(up_left, down_left),
            Self::square_dist(up_left, down_right),
            Self::square_dist(up_right, down_left),
            Self::square_dist(up_right, down_right),
            Self::square_dist(down_left, down_right),
        ];

        d.sort_unstable();

        // Check the 3 conditions:
        // 1. Side > 0 (distinct points)
        // 2. 4 equal sides
        // 3. 2 equal diagonals, equal to twice the square of the side
        d[0] > 0 && d[0] == d[1] && d[1] == d[2] && d[2] == d[3] && d[4] == d[5] && d[4] == 2 * d[0]
    }

    pub fn new(
        up_left: Point,
        up_right: Point,
        down_left: Point,
        down_right: Point,
    ) -> Result<Self, &'static str> {
        if Self::is_square(&up_left, &up_right, &down_left, &down_right) {
            Ok(Self {
                up_left: up_left,
                up_right: up_right,
                down_left: down_left,
                down_right: down_right,
            })
        } else {
            Err("Not a valid square")
        }
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        let mut used = [false; 4];
        self.corners().iter().all(|p| {
            other.corners().iter().enumerate().any(|(j, q)| {
                if !used[j] && p == q {
                    used[j] = true;
                    true
                } else {
                    false
                }
            })
        })
    }
}

impl Hash for Square {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.sorted().hash(state);
    }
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

fn find_squares_all_rotations(
    matrix: &Vec<Vec<char>>,
    up_left_point: Point,
    matrix_size: &usize,
) -> HashSet<Square> {
    let mut squares: HashSet<Square> = HashSet::new();
    let x = up_left_point.x;
    let y = up_left_point.y;
    let mut square: Option<Square>;
    let mut corners: [&Point; 4];
    let mut square_size = 0;
    let mut rotation = 0;

    while square_size < *matrix_size {
        square_size += 1;

        square = (|| {
            Square::new(
                Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                Point {
                    x: x.checked_add(square_size)?,
                    y: up_left_point.y,
                },
                Point {
                    x,
                    y: y.checked_add(square_size)?,
                },
                Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_add(square_size)?,
                },
            )
            .ok()
        })();

        if let Some(sq) = square {
            corners = [&sq.up_left, &sq.down_left, &sq.up_right, &sq.down_right];

            if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#')) {
                squares.insert(sq);
            }
        }

        while rotation < *matrix_size {
            rotation += 1;

            // square rotated
            square = (|| {
                Square::new(
                    Point {
                        x: up_left_point.x,
                        y: up_left_point.y,
                    },
                    Point {
                        x: x.checked_add(square_size)?,
                        y: y.checked_sub(rotation)?,
                    },
                    Point {
                        x: x.checked_add(rotation)?,
                        y: y.checked_add(square_size)?,
                    },
                    Point {
                        x: x.checked_add(square_size).unwrap().checked_add(rotation)?,
                        y: y.checked_add(square_size).unwrap().checked_sub(rotation)?,
                    },
                )
                .ok()
            })();

            if let Some(sq) = square {
                corners = [&sq.up_left, &sq.down_left, &sq.up_right, &sq.down_right];

                if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#')) {
                    squares.insert(sq);
                }
            }
        }

        // diamond
        square = (|| {
            Square::new(
                Point {
                    x: up_left_point.x,
                    y: up_left_point.y,
                },
                Point {
                    x: x.checked_add(square_size)?,
                    y: square_size.checked_sub(y)?,
                },
                Point {
                    x: (square_size * 2).checked_add(x)?,
                    y,
                },
                Point {
                    x: x.checked_add(square_size)?,
                    y: y.checked_add(square_size)?,
                },
            )
            .ok()
        })();

        if let Some(sq) = square {
            corners = [&sq.up_left, &sq.down_left, &sq.up_right, &sq.down_right];

            if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#')) {
                squares.insert(sq);
            }
        }

        // square rotated
        rotation = 0;
        while rotation < *matrix_size {
            rotation += 1;

            square = (|| {
                Square::new(
                    Point {
                        x: up_left_point.x,
                        y: up_left_point.y,
                    },
                    Point {
                        x: x.checked_add(square_size)?,
                        y: y.checked_add(rotation)?,
                    },
                    Point {
                        x: x.checked_sub(rotation)?,
                        y: y.checked_add(square_size)?,
                    },
                    Point {
                        x: x.checked_add(square_size).unwrap().checked_sub(rotation)?,
                        y: y.checked_add(square_size).unwrap().checked_add(rotation)?,
                    },
                )
                .ok()
            })();

            if let Some(sq) = square {
                corners = [&sq.up_left, &sq.down_left, &sq.up_right, &sq.down_right];

                if corners.iter().all(|c| get(matrix, c.x, c.y) == Some(&'#')) {
                    squares.insert(sq);
                }
            }
        }
    }
    squares
}

pub fn part_2(input_path: Option<&str>) -> usize {
    let file = File::open(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
    let reader = BufReader::new(file);

    let matrix = build_matrix(reader);
    let mut squares: HashSet<Square> = HashSet::new();

    let matrix_size: usize = matrix.len();

    for (y, row) in matrix.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            // println!("({x}, {y}): {cell}");
            if cell == &'#' {
                squares.extend(find_squares_all_rotations(
                    &matrix,
                    Point { x, y },
                    &matrix_size,
                ));
            }
        }
    }
    squares.len()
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
    #[case(Some(SMALL_TEST_INPUT_DATA_1))]
    #[case(Some(SMALL_TEST_INPUT_DATA_11))]
    #[case(Some(SMALL_TEST_INPUT_DATA_12))]
    #[case(Some(SMALL_TEST_INPUT_DATA_18))]
    #[case(Some(SMALL_TEST_INPUT_DATA_13))]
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
        assert_eq!(super::part_2(None), 1119);
    }
}
