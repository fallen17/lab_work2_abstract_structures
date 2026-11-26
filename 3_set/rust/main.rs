mod hashSet;
mod subsets;

use subsets::{find_max_pair, read_subsets};

fn main() {
    let sets = read_subsets();
    find_max_pair(&sets);
}