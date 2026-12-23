use std::{collections::HashSet, fs::read_to_string};

#[derive(PartialEq, Debug, Clone, Copy)]
enum ButtonPress {
    Value(u32),
    Multiplication(u32),
    Division(u32),
    Replace(char, char),
    Octal,
    Backspace,
    None,
}

fn main() {
    let input = read_to_string("fixtures/day05/input.txt").expect("file to exist");
    let button_presses = serialize(&input);

    let sum = solve(&button_presses, Some(3));
    println!(
        "Sum of all distinct numbers from combinations of three buttons is {}",
        sum
    );

    let all_sum = solve(&button_presses, None);
    println!(
        "Sum of all distinct numbers from any combination is {}",
        all_sum
    );
}

fn solve(button_presses: &Vec<ButtonPress>, n: Option<usize>) -> u32 {
    let mut numbers: HashSet<u32> = HashSet::new();

    fn evaluate(
        numbers: &mut HashSet<u32>,
        button_presses: &Vec<ButtonPress>,
        cursor: u32,
        depth: usize,
        max_depth: Option<usize>,
    ) {
        if max_depth.is_some() && Some(depth) == max_depth {
            return;
        }

        for button in button_presses {
            let outcome = press_button(cursor, *button);
            if numbers.insert(outcome) {
                evaluate(numbers, button_presses, outcome, depth + 1, max_depth);
            }
        }
    }

    evaluate(&mut numbers, button_presses, 0, 0, n);
    numbers.iter().sum()
}

fn serialize(input: &str) -> Vec<ButtonPress> {
    let mut presses: Vec<ButtonPress> = input
        .split_whitespace()
        .map(|s| segment_to_button(s))
        .collect();
    presses.push(ButtonPress::None);
    presses
}

fn press_button(state: u32, button_press: ButtonPress) -> u32 {
    let outcome = match button_press {
        ButtonPress::Value(a) => match state {
            0 => a,
            _ => format!("{}{}", state.to_string(), a)
                .parse::<u32>()
                .unwrap(),
        },
        ButtonPress::Multiplication(a) => state * a,
        ButtonPress::Division(a) => state / a,
        ButtonPress::Replace(a, b) => {
            let replaced: String = state
                .to_string()
                .chars()
                .map(|c| if c == a { b } else { c })
                .filter(|c| !c.is_whitespace())
                .collect();
            replaced
                .parse::<u32>()
                .expect("replacement to be valid int")
        }
        ButtonPress::Octal => format!("{:o}", state).parse::<u32>().unwrap(),
        ButtonPress::Backspace => state
            .to_string()
            .strip_suffix(|c: char| c.is_ascii_digit())
            .map(|v| if v.is_empty() { "0" } else { v })
            .unwrap()
            .parse::<u32>()
            .unwrap(),
        ButtonPress::None => state,
    };
    match outcome.checked_ilog10().unwrap_or(0) + 1 > 4 {
        true => state,
        false => outcome,
    }
}

fn segment_to_button(segment: &str) -> ButtonPress {
    match segment {
        s if s.len() == 3 => {
            let v = s
                .strip_circumfix("[", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Value(v)
        }
        s if s.contains("*") => {
            let v = s
                .strip_circumfix("[*", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Multiplication(v)
        }
        s if s.contains("/") => {
            let v = s
                .strip_circumfix("[/", "]")
                .expect("value button to be encapsulated in square brackets")
                .parse::<u32>()
                .expect("string to be a number");
            ButtonPress::Division(v)
        }
        s if s.contains("->") => {
            let ab = s
                .strip_circumfix("[", "]")
                .expect("value button to be encapsulated in square brackets");
            let (a, b) = ab
                .split_once("->")
                .map(|v| {
                    let da = v.0.chars().next().unwrap();
                    let db = v.1.chars().next().unwrap();
                    (da, db)
                })
                .unwrap();
            ButtonPress::Replace(a, b)
        }
        "[oct]" => ButtonPress::Octal,
        "[bksp]" => ButtonPress::Backspace,
        s => panic!("Button '{}' was not matched", s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_backspace() {
        let press = segment_to_button("[bksp]");
        assert_eq!(press, ButtonPress::Backspace);
    }

    #[test]
    fn test_segment_octal() {
        let press = segment_to_button("[oct]");
        assert_eq!(press, ButtonPress::Octal);
    }

    #[test]
    fn test_segment_value() {
        let press = segment_to_button("[5]");
        assert_eq!(press, ButtonPress::Value(5));
    }

    #[test]
    fn test_segment_replace() {
        let press = segment_to_button("[1->2]");
        assert_eq!(press, ButtonPress::Replace('1', '2'));
    }

    #[test]
    fn test_segment_division() {
        let press = segment_to_button("[/2]");
        assert_eq!(press, ButtonPress::Division(2));
    }

    #[test]
    fn test_segment_multiply() {
        let press = segment_to_button("[*2]");
        assert_eq!(press, ButtonPress::Multiplication(2));
    }

    #[test]
    fn test_press_button_backspace() {
        let press = press_button(52, ButtonPress::Backspace);
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_backspace_single_digit() {
        let press = press_button(5, ButtonPress::Backspace);
        assert_eq!(press, 0);
    }

    #[test]
    fn test_press_button_backspace_none() {
        let press = press_button(0, ButtonPress::Backspace);
        assert_eq!(press, 0);
    }

    #[test]
    fn test_press_button_octal() {
        let press: u32 = press_button(press_button(123, ButtonPress::Octal), ButtonPress::Octal);
        assert_eq!(press, 255);
    }

    #[test]
    fn test_press_button_value() {
        let press = press_button(50, ButtonPress::Value(5));
        assert_eq!(press, 505);
    }

    #[test]
    fn test_press_button_value_none() {
        let press = press_button(0, ButtonPress::Value(5));
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_replace() {
        let press = press_button(123, ButtonPress::Replace('2', '5'));
        assert_eq!(press, 153);
    }

    #[test]
    fn test_press_button_replace_none() {
        let press = press_button(123, ButtonPress::Replace('5', '5'));
        assert_eq!(press, 123);
    }

    #[test]
    fn test_press_button_replace_zero() {
        let press = press_button(0, ButtonPress::Replace('0', '9'));
        assert_eq!(press, 9);
    }

    #[test]
    fn test_press_button_division() {
        let press = press_button(10, ButtonPress::Division(2));
        assert_eq!(press, 5);
    }

    #[test]
    fn test_press_button_division_floor() {
        let press = press_button(9, ButtonPress::Division(2));
        assert_eq!(press, 4);
    }

    #[test]
    fn test_press_button_multiply() {
        let press = press_button(10, ButtonPress::Multiplication(2));
        assert_eq!(press, 20);
    }

    #[test]
    fn test_press_button_multiply_more_than_four_digits() {
        let press = press_button(8192, ButtonPress::Multiplication(2));
        assert_eq!(press, 8192);
    }
}
