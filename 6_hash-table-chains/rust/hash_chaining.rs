use std::alloc::{alloc, dealloc, Layout};
use std::ptr;

struct Node {
    key: String,
    value: String,
    next: *mut Node,
}

impl Node {
    fn new(key: String, value: String) -> *mut Node {
        let node = Box::new(Node {
            key,
            value,
            next: ptr::null_mut(),
        });
        Box::into_raw(node)
    }
}

pub struct HashTableChaining {
    buckets: *mut *mut Node,
    capacity: usize,
}

impl HashTableChaining {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0, "Вместимость таблицы должна быть больше 0");
        let layout = Layout::array::<*mut Node>(cap).unwrap();
        let buckets = unsafe {
            let ptr = alloc(layout) as *mut *mut Node;
            if ptr.is_null() {
                panic!("Ошибка выделения памяти");
            }
            for i in 0..cap {
                *ptr.add(i) = ptr::null_mut();
            }
            ptr
        };

        HashTableChaining {
            buckets,
            capacity: cap,
        }
    }

    fn hash(&self, key: &str) -> usize {
        let mut sum: u32 = 0;
        let bytes = key.as_bytes();
        let len = bytes.len();
        let mut i = 0;

        while i < len {
            let mut part: u32 = 0;
            let mut j = 0;
            while j < 3 && (i + j) < len {
                part = part * 256 + (bytes[i + j] as u32);
                j += 1;
            }
            sum = sum.wrapping_add(part);
            i += 3;
        }

        (sum % (self.capacity as u32)) as usize
    }

    pub fn find(&self, key: &str) -> Option<String> {
        let index = self.hash(key);
        unsafe {
            let mut curr = *self.buckets.add(index);
            while !curr.is_null() {
                if (*curr).key == key {
                    return Some((*curr).value.clone());
                }
                curr = (*curr).next;
            }
        }
        None
    }

    pub fn insert(&mut self, key: &str, value: &str) {
        let index = self.hash(key);
        unsafe {
            let mut curr = *self.buckets.add(index);
            while !curr.is_null() {
                if (*curr).key == key {
                    (*curr).value = value.to_string();
                    return;
                }
                curr = (*curr).next;
            }

            let new_node = Node::new(key.to_string(), value.to_string());
            (*new_node).next = *self.buckets.add(index);
            *self.buckets.add(index) = new_node;
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let index = self.hash(key);
        unsafe {
            let mut curr = *self.buckets.add(index);
            let mut prev: *mut Node = ptr::null_mut();

            while !curr.is_null() {
                if (*curr).key == key {
                    if prev.is_null() {
                        *self.buckets.add(index) = (*curr).next;
                    } else {
                        (*prev).next = (*curr).next;
                    }
                    drop(Box::from_raw(curr));
                    return true;
                }
                prev = curr;
                curr = (*curr).next;
            }
        }
        false
    }

    pub fn debug_print(&self) {
        println!("\n\tСостояние таблицы (метод цепочек)");
        unsafe {
            for i in 0..self.capacity {
                print!("[{}] : ", i);
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    print!("{}:{} -> ", (*curr).key, (*curr).value);
                    curr = (*curr).next;
                }
                println!("null");
            }
        }
        println!("...");
    }
}

impl Drop for HashTableChaining {
    fn drop(&mut self) {
        unsafe {
            for i in 0..self.capacity {
                let mut curr = *self.buckets.add(i);
                while !curr.is_null() {
                    let temp = curr;
                    curr = (*curr).next;
                    drop(Box::from_raw(temp));
                }
            }
            let layout = Layout::array::<*mut Node>(self.capacity).unwrap();
            dealloc(self.buckets as *mut u8, layout);
        }
    }
}