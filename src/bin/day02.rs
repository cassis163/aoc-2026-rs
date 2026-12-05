use std::fs::read_to_string;

const WAYPOINTS_PATTERN: &'static str = "roygbv";
const REARRANGE_ORDER: &'static str = "rvbgyo";

fn main() {
    let program: Vec<char> = read_to_string("fixtures/day02/input.txt")
        .expect("file to be present")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut index = 0;
    let mut distance = 0;
    for instruction in &program {
        distance += run_instruction(&mut index, *instruction).unwrap();
    }
    println!("Robot travelled distance of {}", distance);

    let mut r_index = 0;
    let mut r_distance = 0;
    let r_program = rearrange_program(&program);
    for instruction in &r_program {
        r_distance += run_instruction(&mut r_index, *instruction).unwrap();
    }
    println!("Robot travelled maximized distance of {}", r_distance);
}

fn rearrange_program(program: &Vec<char>) -> Vec<char> {
    let mut rearranged: Vec<char> = vec![];
    for c in REARRANGE_ORDER.chars() {
        let amount = program.iter().filter(|x| **x == c).count();
        rearranged.append(&mut vec![c].repeat(amount));
    }
    rearranged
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

    #[test]
    fn test_rearrange_program() {
        let program = vec!['r', 'b', 'r', 'g'];
        let r_program = rearrange_program(&program);
        assert_eq!(r_program, vec!['r', 'r', 'b', 'g']);
    }
}
