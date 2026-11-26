mod keyHashMap;
mod lfuCache;
mod list;

use lfuCache::LFUCache;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        return;
    }

    let mut tokens = input.split_whitespace();
    let cap: usize = match tokens.next().and_then(|t| t.parse().ok()) {
        Some(v) => v,
        None => return,
    };
    let q: usize = match tokens.next().and_then(|t| t.parse().ok()) {
        Some(v) => v,
        None => return,
    };

    let mut cache = LFUCache::new(cap);

    for _ in 0..q {
        let query = match tokens.next() {
            Some(cmd) => cmd,
            None => break,
        };
        if query == "SET" {
            let x: i32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0);
            let y: i32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0);
            cache.set(x, y);
        } else if query == "GET" {
            let x: i32 = tokens.next().and_then(|t| t.parse().ok()).unwrap_or(0);
            print!("{} ", cache.get(x));
        }
    }
    println!();
}