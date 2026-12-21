use std::collections::HashMap;
use std::fs;
use std::ops::{Div, Mul, Sub};

#[derive(Debug, Clone)]
enum Instruction<'a> {
    Between(&'a str, &'a str),
    At(i32, i32),
    From(i32, i32, &'a str),
}

/// Exact rational number, always normalized (gcd-reduced, positive denominator).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fraction {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Fraction {
    fn new(num: i128, den: i128) -> Self {
        let g = gcd(num, den).max(1);
        let sign = if den < 0 { -1 } else { 1 };
        Fraction {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    fn zero() -> Self {
        Fraction::new(0, 1)
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }
}

impl Sub for Fraction {
    type Output = Fraction;
    fn sub(self, rhs: Fraction) -> Fraction {
        Fraction::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

impl Mul for Fraction {
    type Output = Fraction;
    fn mul(self, rhs: Fraction) -> Fraction {
        Fraction::new(self.num * rhs.num, self.den * rhs.den)
    }
}

impl Div for Fraction {
    type Output = Fraction;
    fn div(self, rhs: Fraction) -> Fraction {
        Fraction::new(self.num * rhs.den, self.den * rhs.num)
    }
}

fn part_1(input_path: &str, lookup_node: &str) -> (i32, i32) {
    let input = fs::read_to_string(input_path).unwrap();
    let mut statements: Vec<(&str, Instruction)> = Vec::new();

    for input_line in input.lines() {
        let (node, reference) = input_line.split_once("is").unwrap();

        statements.push((node.trim(), get_instruction(reference.trim())));
    }
    find_coordinates(&mut statements, lookup_node)
}

/// Turns one statement into a linear equation: sum(coef * node) = (rhs_x, rhs_y).
fn to_equation<'a>(node: &'a str, instruction: &Instruction<'a>) -> (Vec<(&'a str, i64)>, i64, i64) {
    match *instruction {
        Instruction::At(x, y) => (vec![(node, 1)], x as i64, y as i64),
        Instruction::From(dx, dy, other) => (vec![(node, 1), (other, -1)], dx as i64, dy as i64),
        Instruction::Between(left, right) => (vec![(node, 2), (left, -1), (right, -1)], 0, 0),
    }
}

fn find_coordinates(statements: &mut [(&str, Instruction)], lookup_node: &str) -> (i32, i32) {
    let equations: Vec<_> = statements
        .iter_mut()
        .map(|(node, instruction)| to_equation(node, instruction))
        .collect();

    let mut index: HashMap<&str, usize> = HashMap::new();
    for (coefficients, _, _) in &equations {
        for (node, _) in coefficients {
            let next = index.len();
            index.entry(node).or_insert(next);
        }
    }
    let n = index.len();

    // Augmented matrix: n coefficient columns, then rhs_x and rhs_y.
    let mut matrix: Vec<Vec<Fraction>> = equations
        .iter()
        .map(|(coefficients, x, y)| {
            let mut row = vec![Fraction::zero(); n + 2];
            for &(node, coef) in coefficients {
                let col = index[node];
                row[col] = Fraction::new(row[col].num + coef as i128 * row[col].den, row[col].den);
            }
            row[n] = Fraction::new(*x as i128, 1);
            row[n + 1] = Fraction::new(*y as i128, 1);
            row
        })
        .collect();

    // Gauss-Jordan elimination.
    let mut pivot_row_of_col: HashMap<usize, usize> = HashMap::new();
    let mut row = 0;
    for col in 0..n {
        let Some(pivot) = (row..matrix.len()).find(|&r| !matrix[r][col].is_zero()) else {
            continue;
        };
        matrix.swap(row, pivot);
        let pivot_value = matrix[row][col];
        matrix[row].iter_mut().for_each(|v| *v = *v / pivot_value);

        let pivot_row = matrix[row].clone();
        for (r, other) in matrix.iter_mut().enumerate() {
            let factor = other[col];
            if r != row && !factor.is_zero() {
                other
                    .iter_mut()
                    .zip(&pivot_row)
                    .for_each(|(v, p)| *v = *v - factor * *p);
            }
        }
        pivot_row_of_col.insert(col, row);
        row += 1;
    }

    let col = index[lookup_node];
    let solved = &matrix[pivot_row_of_col[&col]];
    assert!(
        (0..n).all(|c| c == col || solved[c].is_zero()),
        "{lookup_node} is not uniquely determined"
    );
    let (x, y) = (solved[n], solved[n + 1]);
    assert!(x.den == 1 && y.den == 1, "{lookup_node} has non-integer coordinates");
    (x.num as i32, y.num as i32)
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
        assert_eq!(super::part_1(SMALL_TEST_INPUT_DATA_1, "X"), (14327, 13754));
    }
}
