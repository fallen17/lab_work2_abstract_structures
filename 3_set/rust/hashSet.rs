use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::iter;

struct Node {
    key: String,
    value: String,
    next: Option<Box<Node>>,
}

pub struct hashSet {
    buckets: Box<[Option<Box<Node>>]>,
    capacity: usize,
    element_count: usize,
}

impl hashSet {
    pub fn new(initial_capacity: usize) -> Self {
        let buckets = iter::repeat_with(|| None)
            .take(initial_capacity)
            .collect::<Box<[Option<Box<Node>>]>>();

        Self {
            buckets,
            capacity: initial_capacity,
            element_count: 0,
        }
    }

    fn hash_function(&self, key: &str) -> usize {
        let mut hash: u64 = 5381;
        for &byte in key.as_bytes() {
            hash = ((hash << 5).wrapping_add(hash)).wrapping_add(byte as u64);
        }
        (hash as usize) % self.capacity
    }

    pub fn add(&mut self, key: &str, value: &str) {
        let idx = self.hash_function(key);
        let mut current = self.buckets[idx].as_deref_mut();

        while let Some(node) = current {
            if node.key == key {
                node.value = value.to_string();
                return;
            }
            current = node.next.as_deref_mut();
        }

        let new_node = Box::new(Node {
            key: key.to_string(),
            value: value.to_string(),
            next: self.buckets[idx].take(),
        });
        self.buckets[idx] = Some(new_node);
        self.element_count += 1;
    }

    pub fn del(&mut self, key: &str) -> bool {
        let idx = self.hash_function(key);
        let mut current = &mut self.buckets[idx];

        while let Some(node) = current {
            if node.key == key {
                *current = node.next.take();
                self.element_count -= 1;
                return true;
            }
            current = &mut current.as_mut().unwrap().next;
        }
        false
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        let idx = self.hash_function(key);
        let mut current = self.buckets[idx].as_deref();

        while let Some(node) = current {
            if node.key == key {
                return Some(&node.value);
            }
            current = node.next.as_deref();
        }
        None
    }

    pub fn load_from_file(&mut self, filename: &str) {
        if let Ok(content) = fs::read_to_string(filename) {
            let mut words = content.split_whitespace();
            while let (Some(key), Some(val)) = (words.next(), words.next()) {
                self.add(key, val);
            }
        }
    }

    pub fn save_to_file(&self, filename: &str) {
        let file = match File::create(filename) {
            Ok(f) => f,
            Err(_) => {
                eprintln!("Ошибка записи в файл: {}", filename);
                return;
            }
        };

        let mut writer = BufWriter::new(file);
        for bucket in self.buckets.iter() {
            let mut current = bucket.as_deref();
            while let Some(node) = current {
                let _ = writeln!(writer, "{} {}", node.key, node.value);
                current = node.next.as_deref();
            }
        }
    }
}