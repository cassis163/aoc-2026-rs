use std::cmp::min;
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("fixtures/day03/input.txt").expect("file to exist");
    let grid = get_grid(sanitize_input(input));
    let squares = count_squares(&grid);
    println!("Amount of squares is {}", squares);
}

fn sanitize_input(s: String) -> Vec<String> {
    s.lines()
        .filter(|l| !l.is_empty())
        .map(|l| String::from(l.trim()))
        .collect()
}

fn get_grid(lines: Vec<String>) -> Vec<Vec<char>> {
    lines.iter().map(|l| l.chars().collect()).collect()
}

fn count_squares(grid: &Vec<Vec<char>>) -> u32 {
    let mut squares = 0;
    let max_y = grid.len() - 1;
    for y in 0..max_y {
        let row = &grid[y];
        let max_x = row.len() - 1;
        for x in 0..max_x {
            let cell = &row[x];
            if *cell != '#' {
                continue;
            }

            let max_square_size = min(grid.len() - x, row.len() - y);
            for s in 1..max_square_size {
                let empty_row = &vec![];
                let tr_cell = row.get(x + s).unwrap_or(&'.');
                let bl_cell = grid.get(y + s).unwrap_or(empty_row).get(x).unwrap_or(&'.');
                let br_cell = grid
                    .get(y + s)
                    .unwrap_or(empty_row)
                    .get(x + s)
                    .unwrap_or(&'.');
                if *tr_cell == '#' && *bl_cell == '#' && *br_cell == '#' {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_square_count(fixture: &str, expected: u32) {
        let grid = get_grid(sanitize_input(String::from(fixture)));
        assert_eq!(count_squares(&grid), expected);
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
}
