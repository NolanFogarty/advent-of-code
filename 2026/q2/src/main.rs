use std::collections::HashMap;

fn main() {
    let input = util::get_file().replace("\n", "");
    let distance_map: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut distance = 0;
    let mut cur_char: char = 'r';
    println!("roygbv");
    println!("012345");
    for ch in input.chars() {
        if cur_char == ch {
            distance += 6;
        } else {
            let cur = distance_map.get(&cur_char).expect("failed to get cur");
            let next = distance_map.get(&ch).expect("failed to get next");
            let dist = (next - cur + 6) % 6;
            println!("{cur_char} -> {ch} = {}", dist);
            distance += dist;
            cur_char = ch;
        }
    }
    println!("q2a: {}", distance);
}
