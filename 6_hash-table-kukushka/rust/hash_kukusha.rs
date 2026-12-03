#[derive(Clone, Default)]
struct Entry {
    key: String,
    value: String,
    occupied: bool,
}

struct Node {
    key: String,
    value: String,
    next: Option<Box<Node>>,
}

impl Node {
    fn new(k: String, v: String) -> Box<Self> {
        Box::new(Self {
            key: k,
            value: v,
            next: None,
        })
    }
}

pub struct KukuStash {
    table1: Box<[Entry]>,
    table2: Box<[Entry]>,
    capacity: usize,
    max_loop: usize,
    stash_head: Option<Box<Node>>,
}

impl KukuStash {
    pub fn new(cap: usize, loop_limit: usize) -> Self {
        Self {
            table1: vec![Entry::default(); cap].into_boxed_slice(),
            table2: vec![Entry::default(); cap].into_boxed_slice(),
            capacity: cap,
            max_loop: loop_limit,
            stash_head: None,
        }
    }

    fn hash1(&self, key: &str) -> usize {
        let mut sum: u32 = 0;
        for chunk in key.as_bytes().chunks(3) {
            let mut part: u32 = 0;
            for &b in chunk {
                part = part * 256 + (b as u32);
            }
            sum = sum.wrapping_add(part);
        }
        (sum as usize) % self.capacity
    }

    fn hash2(&self, key: &str) -> usize {
        let mut sum: u32 = 0;
        for (block_index, chunk) in key.as_bytes().chunks(3).enumerate() {
            let mut part: u32 = 0;
            if block_index % 2 == 1 {
                for &b in chunk.iter().rev() {
                    part = part * 256 + (b as u32);
                }
            } else {
                for &b in chunk {
                    part = part * 256 + (b as u32);
                }
            }
            sum = sum.wrapping_add(part);
        }

        if sum == 0 {
            sum = 1;
        }

        (sum as usize) % self.capacity
    }

    fn insert_to_stash(&mut self, key: String, value: String) {
        let mut new_node = Node::new(key, value);
        new_node.next = self.stash_head.take();
        self.stash_head = Some(new_node);
    }

    pub fn contains(&self, key: &str) -> bool {
        self.find(key).is_some()
    }

    pub fn find(&self, key: &str) -> Option<&str> {
        let h1 = self.hash1(key);
        if self.table1[h1].occupied && self.table1[h1].key == key {
            return Some(&self.table1[h1].value);
        }

        let h2 = self.hash2(key);
        if self.table2[h2].occupied && self.table2[h2].key == key {
            return Some(&self.table2[h2].value);
        }

        let mut curr = self.stash_head.as_deref();
        while let Some(node) = curr {
            if node.key == key {
                return Some(&node.value);
            }
            curr = node.next.as_deref();
        }
        None
    }

    pub fn insert(&mut self, key: &str, value: &str) {
        let h1_init = self.hash1(key);
        if self.table1[h1_init].occupied && self.table1[h1_init].key == key {
            self.table1[h1_init].value = value.to_string();
            return;
        }

        let h2_init = self.hash2(key);
        if self.table2[h2_init].occupied && self.table2[h2_init].key == key {
            self.table2[h2_init].value = value.to_string();
            return;
        }

        let mut curr = self.stash_head.as_deref_mut();
        while let Some(node) = curr {
            if node.key == key {
                node.value = value.to_string();
                return;
            }
            curr = node.next.as_deref_mut();
        }

        let mut current_key = key.to_string();
        let mut current_value = value.to_string();
        let mut table_id = 1;

        for _ in 0..(self.max_loop * 2) {
            if table_id == 1 {
                let h1 = self.hash1(&current_key);
                if !self.table1[h1].occupied {
                    self.table1[h1].key = current_key;
                    self.table1[h1].value = current_value;
                    self.table1[h1].occupied = true;
                    return;
                }
                if self.table1[h1].key == current_key {
                    break;
                }

                let evicted_key = std::mem::replace(&mut self.table1[h1].key, current_key);
                let evicted_val = std::mem::replace(&mut self.table1[h1].value, current_value);
                current_key = evicted_key;
                current_value = evicted_val;
                table_id = 2;
            } else {
                let h2 = self.hash2(&current_key);
                if !self.table2[h2].occupied {
                    self.table2[h2].key = current_key;
                    self.table2[h2].value = current_value;
                    self.table2[h2].occupied = true;
                    return;
                }
                if self.table2[h2].key == current_key {
                    break;
                }

                let evicted_key = std::mem::replace(&mut self.table2[h2].key, current_key);
                let evicted_val = std::mem::replace(&mut self.table2[h2].value, current_value);
                current_key = evicted_key;
                current_value = evicted_val;
                table_id = 1;
            }
        }

        if !self.contains(&current_key) {
            println!(
                "Лимит итераций исчерпан. Ключ \"{}\" ушел в список",
                current_key
            );
            self.insert_to_stash(current_key, current_value);
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let h1 = self.hash1(key);
        if self.table1[h1].occupied && self.table1[h1].key == key {
            self.table1[h1].occupied = false;
            self.table1[h1].key.clear();
            self.table1[h1].value.clear();
            return true;
        }

        let h2 = self.hash2(key);
        if self.table2[h2].occupied && self.table2[h2].key == key {
            self.table2[h2].occupied = false;
            self.table2[h2].key.clear();
            self.table2[h2].value.clear();
            return true;
        }

        let mut curr = &mut self.stash_head;
        while let Some(node) = curr {
            if node.key == key {
                *curr = node.next.take();
                return true;
            }
            curr = &mut curr.as_mut().unwrap().next;
        }
        false
    }

    pub fn debug_print(&self) {
        println!("\n \tСостояние таблицы ");
        for i in 0..self.capacity {
            let t1 = if self.table1[i].occupied {
                format!("{}:{}", self.table1[i].key, self.table1[i].value)
            } else {
                "__".to_string()
            };
            let t2 = if self.table2[i].occupied {
                format!("{}:{}", self.table2[i].key, self.table2[i].value)
            } else {
                "__".to_string()
            };
            println!("[{}] T1: {} | T2: {}", i, t1, t2);
        }
        print!("Stash (цепочка): ");
        let mut curr = self.stash_head.as_deref();
        while let Some(node) = curr {
            print!("{}:{} -> ", node.key, node.value);
            curr = node.next.as_deref();
        }
        println!("nullptr\n...");
    }
}