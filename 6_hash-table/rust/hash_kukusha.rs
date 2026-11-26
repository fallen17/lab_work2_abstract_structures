struct Node {
    key: i32,
    next: Option<Box<Node>>,
}

impl Node {
    fn new(k: i32) -> Box<Self> {
        Box::new(Self { key: k, next: None })
    }
}

pub struct KukuStash {
    table1: Box<[i32]>,
    table2: Box<[i32]>,
    occupied1: Box<[bool]>,
    occupied2: Box<[bool]>,
    capacity: usize,
    max_loop: usize,
    stash_head: Option<Box<Node>>,
}

impl KukuStash {
    pub fn new(cap: usize, loop_limit: usize) -> Self {
        Self {
            table1: vec![0; cap].into_boxed_slice(),
            table2: vec![0; cap].into_boxed_slice(),
            occupied1: vec![false; cap].into_boxed_slice(),
            occupied2: vec![false; cap].into_boxed_slice(),
            capacity: cap,
            max_loop: loop_limit,
            stash_head: None,
        }
    }

    fn hash1(&self, key: i32) -> usize {
        let mut val = key.unsigned_abs();
        let mut sum: u32 = 0;

        while val > 0 {
            sum += val % 1000;
            val /= 1000;
        }
        (sum as usize) % self.capacity
    }

    fn hash2(&self, key: i32) -> usize {
        let mut val = key.unsigned_abs();
        let mut sum: u32 = 0;
        let mut block_index = 0;

        while val > 0 {
            let mut part = val % 1000;
            if block_index % 2 == 1 {
                let d1 = part % 10;
                let d2 = (part / 10) % 10;
                let d3 = part / 100;
                part = d1 * 100 + d2 * 10 + d3;
            }
            sum += part;
            val /= 1000;
            block_index += 1;
        }

        if sum == 0 {
            sum = 1;
        }

        (sum as usize) % self.capacity
    }

    fn insert_to_stash(&mut self, key: i32) {
        let mut new_node = Node::new(key);
        new_node.next = self.stash_head.take();
        self.stash_head = Some(new_node);
    }

    pub fn contains(&self, key: i32) -> bool {
        let h1 = self.hash1(key);
        if self.occupied1[h1] && self.table1[h1] == key {
            return true;
        }

        let h2 = self.hash2(key);
        if self.occupied2[h2] && self.table2[h2] == key {
            return true;
        }

        let mut curr = self.stash_head.as_deref();
        while let Some(node) = curr {
            if node.key == key {
                return true;
            }
            curr = node.next.as_deref();
        }
        false
    }

    pub fn insert(&mut self, key: i32) {
        if self.contains(key) {
            return;
        }

        let mut current_key = key;
        let mut table_id = 1;

        for _ in 0..(self.max_loop * 2) {
            if table_id == 1 {
                let h1 = self.hash1(current_key);
                if !self.occupied1[h1] {
                    self.table1[h1] = current_key;
                    self.occupied1[h1] = true;
                    return;
                }
                if self.table1[h1] == current_key {
                    break;
                }

                let evicted = self.table1[h1];
                self.table1[h1] = current_key;
                current_key = evicted;
                table_id = 2;
            } else {
                let h2 = self.hash2(current_key);
                if !self.occupied2[h2] {
                    self.table2[h2] = current_key;
                    self.occupied2[h2] = true;
                    return;
                }
                if self.table2[h2] == current_key {
                    break;
                }

                let evicted = self.table2[h2];
                self.table2[h2] = current_key;
                current_key = evicted;
                table_id = 1;
            }
        }

        if !self.contains(current_key) {
            println!(
                "Лимит итераций исчерпан. Ключ {} ушел в список",
                current_key
            );
            self.insert_to_stash(current_key);
        }
    }

    pub fn remove(&mut self, key: i32) -> bool {
        let h1 = self.hash1(key);
        if self.occupied1[h1] && self.table1[h1] == key {
            self.occupied1[h1] = false;
            return true;
        }

        let h2 = self.hash2(key);
        if self.occupied2[h2] && self.table2[h2] == key {
            self.occupied2[h2] = false;
            return true;
        }

        let mut curr = &mut self.stash_head;
        while let Some(node) = curr {
            if node.key == key {
                *curr = node.next.take();
                return true;
            }
            curr = &mut curr.as_mut().next;
        }
        false
    }

    pub fn debug_print(&self) {
        println!("\n \tСостояние таблицы ");
        for i in 0..self.capacity {
            let t1 = if self.occupied1[i] {
                self.table1[i].to_string()
            } else {
                "__".to_string()
            };
            let t2 = if self.occupied2[i] {
                self.table2[i].to_string()
            } else {
                "__".to_string()
            };
            println!("[{}] T1: {} | T2: {}", i, t1, t2);
        }
        print!("Stash (цепочка): ");
        let mut curr = self.stash_head.as_deref();
        while let Some(node) = curr {
            print!("{} -> ", node.key);
            curr = node.next.as_deref();
        }
        println!("nullptr\n...");
    }
}