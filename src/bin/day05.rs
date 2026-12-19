use std::fs::read_to_string;

#[derive(PartialEq)]
enum ButtonPress {
    Value(u32),
    Multiplication(u32),
    Division(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn main() {
    let input = read_to_string("fixtures/day05/example.txt").expect("file to exist");
    let button_presses = serialize(&input);

    let mut sum = 0;
    for a in &button_presses {
        for b in &button_presses {
            if b == a {
                continue;
            }
            for c in &button_presses {
                if c == a || c == b {
                    continue;
                }

                for x in [a, b, c] {
                    sum += press_button(sum, x);
                }
            }
        }
    }

    println!("sum is {}", sum);
}

fn serialize(input: &str) -> Vec<ButtonPress> {
    input
        .split_whitespace()
        .map(|s| segment_to_button(s))
        .collect()
}

fn press_button(state: u32, button_press: &ButtonPress) -> u32 {
    match button_press {
        ButtonPress::Value(a) => match state {
            0 => *a,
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
                .map(|c| {
                    let v = c.to_string().parse::<u32>().expect("digit to be valid int");
                    if v == *a {
                        char::from_u32(*b).expect("replacement to be valid int")
                    } else {
                        c
                    }
                })
                .filter(|c| !c.is_whitespace())
                .collect();
            println!("fuck {}", replaced);
            replaced
                .parse::<u32>()
                .expect("replacement to be valid int")
        }
        ButtonPress::Octal => u32::from_str_radix(&state.to_string(), 8).unwrap(),
        ButtonPress::Backspace => state
            .to_string()
            .strip_suffix(|c: char| c.is_ascii_digit())
            .unwrap_or("0")
            .parse::<u32>()
            .unwrap(),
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
                .map(|v| (v.0.parse::<u32>().unwrap(), v.1.parse::<u32>().unwrap()))
                .unwrap();
            ButtonPress::Replace(a, b)
        }
        "[oct]" => ButtonPress::Octal,
        "[bksp]" => ButtonPress::Backspace,
        s => panic!("Button '{}' was not matched", s),
    }
}
