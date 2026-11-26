mod array;
mod pyramide;

use array::Array;
use pyramide::calc_max_pyr_h;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        return;
    }

    let mut tokens = input.split_whitespace();
    let n: usize = match tokens.next().and_then(|t| t.parse().ok()) {
        Some(val) => val,
        None => return,
    };

    let mut blocks = Array::init(n);

    for _ in 0..n {
        let w: i64 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0);
        let h: i64 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0);
        blocks.push_back(format!("{} {}", w, h));
    }

    println!("{}", calc_max_pyr_h(&mut blocks));
}