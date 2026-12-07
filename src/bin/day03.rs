use std::{collections::HashSet, fs::read_to_string};

type Point = (i32, i32);

fn main() {
    let input = read_to_string("fixtures/day03/input.txt").expect("file to exist");
    let points = get_points(sanitize_input(input));
    let squares = count_squares(&points, false);
    println!("Amount of squares is {}", squares);

    let with_rotated_squares = count_squares(&points, true);
    println!(
        "Amount of squares including rotated ones is {}",
        with_rotated_squares
    );
}

fn sanitize_input(s: String) -> Vec<String> {
    s.lines()
        .filter(|l| !l.is_empty())
        .map(|l| String::from(l.trim()))
        .collect()
}

fn get_points(lines: Vec<String>) -> HashSet<Point> {
    let grid: Vec<Vec<char>> = lines.iter().map(|l| l.chars().collect()).collect();
    let mut points: HashSet<Point> = HashSet::new();
    let empty_row = &vec![];
    for y in 0..grid.len() {
        let row = grid.get(y).unwrap_or(empty_row);
        for x in 0..row.len() {
            if row.get(x).filter(|v| **v == '#').is_some() {
                let vx = i32::try_from(x).expect("Value does not fit in i32");
                let vy = i32::try_from(y).expect("Value does not fit in i32");
                points.insert((vx, vy));
            }
        }
    }
    points
}

fn count_squares(points: &HashSet<Point>, count_rotated: bool) -> u32 {
    let mut squares: HashSet<[Point; 4]> = HashSet::new();
    for a in points {
        for b in points {
            if *a == *b {
                continue;
            }

            let dx = b.0 - a.0;
            let dy = b.1 - a.1;

            if dx.abs() > 0 && dy.abs() > 0 && !count_rotated {
                continue;
            }

            // E -- F
            // |    |
            // A -- B
            // |    |
            // C -- D

            let e = (a.0 - dy, a.1 + dx);
            let f = (b.0 - dy, b.1 + dx);

            if points.contains(&e) && points.contains(&f) {
                let mut square = [*a, *b, e, f];
                square.sort();
                squares.insert(square);
            }

            let c = (a.0 + dy, a.1 - dx);
            let d = (b.0 + dy, b.1 - dx);

            if points.contains(&c) && points.contains(&d) {
                let mut square = [*a, *b, c, d];
                square.sort();
                squares.insert(square);
            }
        }
    }
    squares.iter().count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_square_count(fixture: &str, expected: u32) {
        let points = get_points(sanitize_input(String::from(fixture)));
        assert_eq!(count_squares(&points, false), expected);
    }

    fn assert_square_count_with_rotated(fixture: &str, expected: u32) {
        let points = get_points(sanitize_input(String::from(fixture)));
        assert_eq!(count_squares(&points, true), expected);
    }

    #[test]
    fn test_count_squares_fixture_dense() {
        assert_square_count(
            "
#####
#####
#####
#####
#####
            ",
            30,
        );
    }

    #[test]
    fn test_count_squares_fixture_fractal() {
        assert_square_count(
            "
#.#.#
.....
#.#.#
.....
#.#.#
                ",
            5,
        );
    }

    #[test]
    fn test_count_squares_fixture_messy() {
        assert_square_count(
            "
.##..
.##.#
.....
#.##.
..##.
                ",
            2,
        );
    }

    #[test]
    fn test_count_squares_fixture_wave() {
        assert_square_count(
            "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
                ",
            2,
        );
    }

    #[test]
    fn test_count_squares_fixture_sizing() {
        assert_square_count(
            "
#...#
.....
..#.#
.....
#.#.#
                ",
            2,
        );
    }

    #[test]
    fn test_count_squares_fixture_outward() {
        assert_square_count(
            "
#..#
.##.
.##.
#..#
                ",
            2,
        );
    }

    #[test]
    fn test_count_squares_fixture_rotated_dense() {
        assert_square_count_with_rotated(
            "
#######
#######
#######
#######
#######
#######
#######
            ",
            196,
        );
    }

    #[test]
    fn test_count_squares_fixture_rotated_messy() {
        assert_square_count_with_rotated(
            "
#.###
.##.#
##.##
.#.#.
.##.#
            ",
            5,
        );
    }
}
