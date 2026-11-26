mod stack;

use stack::Stack;
use std::io::{self, BufRead};

fn remove_inv_par(s: &str) -> String {
    let mut st = Stack::new();
    let mut temp = String::new();

    for ch in s.chars() {
        if ch == '(' {
            st.push("(");
            temp.push(ch);
        } else if ch == ')' {
            if st.head.is_some() {
                st.pop();
                temp.push(ch);
            }
        } else {
            temp.push(ch);
        }
    }

    let mut result = String::new();
    for ch in temp.chars().rev() {
        if ch == '(' && st.head.is_some() {
            st.pop();
        } else {
            result.push(ch);
        }
    }

    result.chars().rev().collect()
}

fn main() {
    let stdin = io::stdin();
    if let Some(Ok(line)) = stdin.lock().lines().next() {
        println!("{}", remove_inv_par(&line));
    }
}