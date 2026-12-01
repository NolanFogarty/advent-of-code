use std::env;
use std::fs;
use std::str::FromStr;

fn get_file_name() -> &'static str {
    if env::var("TEST").unwrap() == "0" {
        return "input.txt";
    }
    "demoinput.txt"
}

pub fn get_file() -> String {
    let file = get_file_name();
    fs::read_to_string(file).expect("unable to read file")
}

pub fn parse_lines<T: FromStr>(input: &str) -> Result<Vec<T>, T::Err> {
    input.lines().map(|s| s.parse::<T>()).collect()
}
