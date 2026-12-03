use std::collections::HashMap;

fn main() {
    let input = util::get_file();
    let res: Vec<u32> = util::parse_lines(&input).expect("failed to parse");
    let mut map: HashMap<u32, usize> = HashMap::new();
    for v in res {
        match map.get(&v) {
            Some(count) => {
                map.insert(v, count + 1);
            }
            None => {
                map.insert(v, 1);
            }
        }
    }
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));
    let num = entries[0].0 * entries[1].0 * entries[2].0;
    println!("q1a: {}", num);
    let len = entries.len();
    let num = entries[len - 1].0 * entries[len - 2].0 * entries[len - 3].0;
    println!("q1b: {}", num);
}
