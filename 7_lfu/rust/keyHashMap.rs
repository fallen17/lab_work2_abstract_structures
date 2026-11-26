use crate::list::Node;
use std::alloc::{alloc, handle_alloc_error, Layout};
use std::cell::RefCell;
use std::ptr;
use std::rc::Rc;

struct Entry {
    key: i32,
    list_node: Rc<RefCell<Node>>,
    next: Option<Box<Entry>>,
}

pub struct KeyHashMap {
    buckets: Box<[Option<Box<Entry>>]>,
    bucket_count: usize,
    current_size: usize,
}

impl KeyHashMap {
    pub fn new(cap: usize) -> Self {
        let bucket_count = if cap > 0 { cap * 2 + 1 } else { 11 };

        let layout = Layout::array::<Option<Box<Entry>>>(bucket_count).unwrap();
        let buckets = unsafe {
            let ptr = alloc(layout) as *mut Option<Box<Entry>>;
            if ptr.is_null() {
                handle_alloc_error(layout);
            }
            for i in 0..bucket_count {
                ptr::write(ptr.add(i), None);
            }
            let slice = ptr::slice_from_raw_parts_mut(ptr, bucket_count);
            Box::from_raw(slice)
        };

        Self {
            buckets,
            bucket_count,
            current_size: 0,
        }
    }

    fn hash(&self, key: i32) -> usize {
        let bc = self.bucket_count as i32;
        let h = key % bc;
        (if h < 0 { h + bc } else { h }) as usize
    }

    pub fn size(&self) -> usize {
        self.current_size
    }

    pub fn get(&self, key: i32) -> Option<Rc<RefCell<Node>>> {
        let idx = self.hash(key);
        let mut curr = self.buckets[idx].as_deref();
        while let Some(entry) = curr {
            if entry.key == key {
                return Some(entry.list_node.clone());
            }
            curr = entry.next.as_deref();
        }
        None
    }

    pub fn put(&mut self, key: i32, node: Rc<RefCell<Node>>) {
        let idx = self.hash(key);
        let mut curr = self.buckets[idx].as_deref_mut();
        while let Some(entry) = curr {
            if entry.key == key {
                entry.list_node = node;
                return;
            }
            curr = entry.next.as_deref_mut();
        }
        let new_entry = Box::new(Entry {
            key,
            list_node: node,
            next: self.buckets[idx].take(),
        });
        self.buckets[idx] = Some(new_entry);
        self.current_size += 1;
    }

    pub fn remove(&mut self, key: i32) {
        let idx = self.hash(key);
        let mut curr = &mut self.buckets[idx];
        while let Some(entry) = curr {
            if entry.key == key {
                *curr = entry.next.take();
                self.current_size -= 1;
                return;
            }
            curr = &mut curr.as_mut().next;
        }
    }
}