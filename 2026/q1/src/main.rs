use std::collections::HashMap;
use std::fs;

fn main() {
    println!("Hello World");
    let input = util::get_file();
    let res: Vec<u32> = util::parse_lines(&input).expect("failed to parse");
    // read the contents of the input file
    // parse lines into i32
    // map number of occurences in hashmap of <i32, usize>
    // take top 3 values, multiple together
}
