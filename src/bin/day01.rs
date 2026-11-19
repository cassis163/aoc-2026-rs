use std::fs::read_to_string;

struct Outcome {
    zeroes: i32,
    zeroes_turned: i32,
    value: i32,
}

fn main() {
    let lines: Vec<String> = read_to_string("fixtures/day01/input.txt")
        .expect("Failed to read input file")
        .lines()
        .map(String::from)
        .collect();

    let outcome = play_rotations(lines);
    println!(
        "Value is {} with {} zeroes and {} zeroes turned",
        outcome.value, outcome.zeroes, outcome.zeroes_turned
    );
}

fn play_rotations(lines: Vec<String>) -> Outcome {
    let mut position = 50;
    let mut zeroes = 0;
    let mut zeroes_turned = 0;

    for line in lines {
        let (direction, str_value) = line.split_at(1);
        let sign = match direction {
            "L" => -1,
            "R" => 1,
            _ => panic!("Direction to be either left or right"),
        };
        let distance = str_value
            .parse::<i32>()
            .expect("Line should be parseable as integer");

        if distance == 0 {
            continue;
        }

        zeroes_turned += count_zeroes_turned(position, sign, distance);
        position = (position + sign * distance).rem_euclid(100);

        if position == 0 {
            zeroes += 1;
        }
    }

    Outcome {
        zeroes,
        value: position,
        zeroes_turned,
    }
}

/// Counts how many times the dial points at `0` during one rotation.
///
/// `position` is the position before the rotation, `sign` is `-1` for left
/// and `1` for right, and `distance` is the number of clicks. The starting
/// position is not counted; every click that lands on `0` is.
fn count_zeroes_turned(position: i32, sign: i32, distance: i32) -> i32 {
    let first_zero = if sign > 0 { 100 - position } else { position };
    let first_zero = if first_zero == 0 { 100 } else { first_zero };

    if distance < first_zero {
        0
    } else {
        1 + (distance - first_zero) / 100
    }
}

#[cfg(test)]
mod tests {
    use std::fs::read_to_string;

    use crate::{count_zeroes_turned, play_rotations};

    #[test]
    fn test_play_rotations_by_example() {
        let lines: Vec<String> = read_to_string("fixtures/day01/example.txt")
            .expect("Failed to read input file")
            .lines()
            .map(String::from)
            .collect();

        let outcome = play_rotations(lines);
        let expected_value = 32;
        let expected_zeroes = 3;
        let expected_zeroes_turned = 6;

        assert_eq!(
            outcome.value, expected_value,
            "test if outcome {} is the same from example, which is {}",
            outcome.value, expected_value
        );
        assert_eq!(
            outcome.zeroes, expected_zeroes,
            "test if amount of zeroes {} is the same from example, which is {}",
            outcome.zeroes, expected_zeroes
        );
        assert_eq!(
            outcome.zeroes_turned, expected_zeroes_turned,
            "test if amount of zeroes turned {} is the same from example, which is {}",
            outcome.zeroes_turned, expected_zeroes_turned
        );
    }

    #[test]
    fn test_play_rotations_zeroes_turned() {
        let cases: Vec<(&str, i32, Vec<String>)> = vec![
            ("left flick", 1, vec![String::from("L51")]),
            ("right flick", 1, vec![String::from("R51")]),
            ("left flicks", 4, vec![String::from("L351")]),
            ("right flicks", 4, vec![String::from("R351")]),
            (
                "nothing over left",
                1,
                vec![String::from("L50"), String::from("L0")],
            ),
            (
                "nothing over right",
                1,
                vec![String::from("R50"), String::from("R0")],
            ),
        ];
        for (description, expected_zeroes_turned, lines) in cases {
            let outcome = play_rotations(lines);
            let actual_zeroes_turned = outcome.zeroes_turned;
            assert_eq!(
                actual_zeroes_turned, expected_zeroes_turned,
                "test if amount of zeroes turned {} is equal to expected {}: {}",
                actual_zeroes_turned, expected_zeroes_turned, description
            );
        }
    }

    #[test]
    fn test_count_zeroes_turned_boundaries() {
        let cases = [
            (50, -1, 51, 1),
            (50, 1, 51, 1),
            (50, -1, 351, 4),
            (50, 1, 351, 4),
            (50, -1, 50, 1),
            (50, 1, 50, 1),
            (0, -1, 1, 0),
            (0, -1, 100, 1),
            (0, 1, 100, 1),
        ];

        for (position, sign, distance, expected) in cases {
            assert_eq!(
                count_zeroes_turned(position, sign, distance),
                expected,
                "position {position}, sign {sign}, distance {distance}"
            );
        }
    }
}
