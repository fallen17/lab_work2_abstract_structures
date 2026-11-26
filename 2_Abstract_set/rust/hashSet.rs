use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::iter;

struct Node {
    key: String,
    next: Option<Box<Node>>,
}

pub struct HashSet {
    buckets: Box<[Option<Box<Node>>]>,
    capacity: usize,
    element_count: usize,
}

impl HashSet {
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
            let c_val = (byte as i8) as i64 as u64;
            hash = ((hash << 5).wrapping_add(hash)).wrapping_add(c_val);
        }
        (hash as usize) % self.capacity
    }

    pub fn add(&mut self, key: &str) -> bool {
        if self.contains(key) {
            return false;
        }

        let idx = self.hash_function(key);
        let new_node = Box::new(Node {
            key: key.to_string(),
            next: self.buckets[idx].take(),
        });
        self.buckets[idx] = Some(new_node);
        self.element_count += 1;
        true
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
            current = &mut current.as_mut().next;
        }
        false
    }

    pub fn contains(&self, key: &str) -> bool {
        let idx = self.hash_function(key);
        let mut current = self.buckets[idx].as_deref();

        while let Some(node) = current {
            if node.key == key {
                return true;
            }
            current = node.next.as_deref();
        }
        false
    }

    pub fn load_from_file(&mut self, filename: &str) {
        if let Ok(content) = fs::read_to_string(filename) {
            for val in content.split_whitespace() {
                self.add(val);
            }
        }
    }

    pub fn save_to_file(&self, filename: &str) {
        let file = match File::create(filename) {
            Ok(f) => f,
            Err(_) => {
                eprintln!(" Ошибка записи в файл: {}", filename);
                return;
            }
        };

        let mut writer = BufWriter::new(file);
        for bucket in self.buckets.iter() {
            let mut current = bucket.as_deref();
            while let Some(node) = current {
                let _ = writeln!(writer, "{}", node.key);
                current = node.next.as_deref();
            }
        }
    }
}