use std::collections::HashMap;
fn main() {
    let input = util::get_file();
    let distance_map: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
}
