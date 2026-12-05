use std::fs::read_to_string;

fn main() {
    let ranges: Vec<String> = read_to_string("fixtures/day02/example.txt")
        .expect("file to be present")
        .split(",")
        .map(String::from)
        .collect();

    let invalid_ids = get_invalid_ids(ranges);
    let sum: i32 = invalid_ids.iter().sum();
    println!("Sum of invalid IDs is {}", sum)
}

fn get_invalid_ids(ranges: Vec<String>) -> Vec<i32> {
    let mut invalid_ids: Vec<i32> = vec![];
    for range in ranges {
        let (left, right) = range.split_once("-").expect("range to be properly formatted");
        let start = left.parse::<i32>().expect("numerical string");
        let end = right.parse::<i32>().expect("numerical string");

    }
    invalid_ids
}

fn is_invalid_id(id: i32) -> bool {
    true
}
