use std::fs::read_to_string;

const WAYPOINTS_PATTERN: &'static str = "roygbv";

fn main() {
    let program: Vec<char> = read_to_string("fixtures/day02/input.txt")
        .expect("file to be present")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut index = 0;
    let mut distance = 0;
    for instruction in program {
        distance += run_instruction(&mut index, instruction).unwrap();
    }
    println!("Robot travelled distance of {}", distance);
}

fn run_instruction(index: &mut usize, instruction: char) -> Result<u32, &str> {
    let mut distance = 0;
    for _ in 0..WAYPOINTS_PATTERN.len() {
        *index += 1;
        if *index >= WAYPOINTS_PATTERN.len() {
            *index = 0;
        };
        distance += 1;
        let color = WAYPOINTS_PATTERN.chars().nth(*index).unwrap();
        if color == instruction {
            return Ok(distance);
        }
    }

    println!("idx {}, char {}", index, instruction);

    Err("Destination does not exist")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_instruction_short() {
        let distance = run_instruction(&mut 0, 'y').unwrap();
        assert_eq!(distance, 2);
    }

    #[test]
    fn test_run_instruction_repeat() {
        let distance = run_instruction(&mut 4, 'r').unwrap();
        assert_eq!(distance, 2);
    }
}
