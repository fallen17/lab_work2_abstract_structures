use crate::keyHashMap::KeyHashMap;
use crate::list::{DoublyLinkedList, Node};
use std::alloc::{alloc, handle_alloc_error, Layout};
use std::cell::RefCell;
use std::ptr;
use std::rc::Rc;

struct FreqEntry {
    freq: usize,
    list: DoublyLinkedList,
    next: Option<Box<FreqEntry>>,
}

struct FreqMap {
    buckets: Box<[Option<Box<FreqEntry>>]>,
    bucket_count: usize,
}

impl FreqMap {
    fn new(cap: usize) -> Self {
        let bucket_count = if cap > 0 { cap * 2 + 1 } else { 11 };
        let layout = Layout::array::<Option<Box<FreqEntry>>>(bucket_count).unwrap();
        let buckets = unsafe {
            let ptr = alloc(layout) as *mut Option<Box<FreqEntry>>;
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
        }
    }

    fn hash(&self, freq: usize) -> usize {
        freq % self.bucket_count
    }

    fn get_or_create_mut(&mut self, freq: usize) -> &mut DoublyLinkedList {
        let idx = self.hash(freq);
        
        let mut exists = false;
        {
            let mut curr = self.buckets[idx].as_deref();
            while let Some(entry) = curr {
                if entry.freq == freq {
                    exists = true;
                    break;
                }
                curr = entry.next.as_deref();
            }
        }

        if !exists {
            let new_entry = Box::new(FreqEntry {
                freq,
                list: DoublyLinkedList::init(),
                next: self.buckets[idx].take(),
            });
            self.buckets[idx] = Some(new_entry);
        }

        let mut curr = self.buckets[idx].as_deref_mut();
        while let Some(entry) = curr {
            if entry.freq == freq {
                return &mut entry.list;
            }
            curr = entry.next.as_deref_mut();
        }
        unreachable!()
    }

    fn remove(&mut self, freq: usize) {
        let idx = self.hash(freq);
        let mut curr = &mut self.buckets[idx];
        while let Some(entry) = curr {
            if entry.freq == freq {
                *curr = entry.next.take();
                return;
            }
            curr = &mut curr.as_mut().next;
        }
    }
}

pub struct LFUCache {
    capacity: usize,
    min_freq: usize,
    key_map: KeyHashMap,
    freq_map: FreqMap,
}

impl LFUCache {
    pub fn new(cap: usize) -> Self {
        Self {
            capacity: cap,
            min_freq: 0,
            key_map: KeyHashMap::new(cap),
            freq_map: FreqMap::new(cap),
        }
    }

    fn pack_data(key: i32, val: i32, freq: usize) -> String {
        format!("{}:{}:{}", key, val, freq)
    }

    fn unpack_data(data: &str) -> (i32, i32, usize) {
        let mut parts = data.split(':');
        let key = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let val = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let freq = parts.next().unwrap_or("0").parse().unwrap_or(0);
        (key, val, freq)
    }

    fn unlink_node(list: &mut DoublyLinkedList, node: &Rc<RefCell<Node>>) {
        let is_head = list
            .head
            .as_ref()
            .map(|h| Rc::ptr_eq(h, node))
            .unwrap_or(false);
        let is_tail = list
            .tail
            .as_ref()
            .map(|t| Rc::ptr_eq(t, node))
            .unwrap_or(false);

        if is_head {
            list.pop_front();
        } else if is_tail {
            list.pop_back();
        } else {
            let prev = node.borrow_mut().prev.take().and_then(|w| w.upgrade());
            let next = node.borrow_mut().next.take();
            if let Some(ref p) = prev {
                p.borrow_mut().next = next.clone();
            }
            if let Some(ref n) = next {
                n.borrow_mut().prev = prev.as_ref().map(Rc::downgrade);
            }
        }
    }

    fn update_freq(&mut self, node: &Rc<RefCell<Node>>) {
        let data = node.borrow().data.clone();
        let (key, val, freq) = Self::unpack_data(&data);

        let is_empty_after_unlink = {
            let list = self.freq_map.get_or_create_mut(freq);
            Self::unlink_node(list, node);
            list.head.is_none()
        };

        if is_empty_after_unlink {
            self.freq_map.remove(freq);
            if freq == self.min_freq {
                self.min_freq += 1;
            }
        }

        let next_freq = freq + 1;
        let next_list = self.freq_map.get_or_create_mut(next_freq);
        next_list.push_front(Self::pack_data(key, val, next_freq));
        if let Some(new_node) = next_list.head.clone() {
            self.key_map.put(key, new_node);
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        if self.capacity == 0 {
            return -1;
        }

        let node = match self.key_map.get(key) {
            Some(n) => n,
            None => return -1,
        };

        let data = node.borrow().data.clone();
        let (_, val, _) = Self::unpack_data(&data);
        self.update_freq(&node);
        val
    }

    pub fn set(&mut self, key: i32, value: i32) {
        if self.capacity == 0 {
            return;
        }

        if let Some(existing) = self.key_map.get(key) {
            let data = existing.borrow().data.clone();
            let (_, _, freq) = Self::unpack_data(&data);
            existing.borrow_mut().data = Self::pack_data(key, value, freq);
            self.update_freq(&existing);
            return;
        }

        if self.key_map.size() == self.capacity {
            let min_list = self.freq_map.get_or_create_mut(self.min_freq);
            if let Ok(tail_data) = min_list.get_back() {
                let (old_key, _, _) = Self::unpack_data(&tail_data);
                self.key_map.remove(old_key);
                min_list.pop_back();
            }
            if min_list.head.is_none() {
                self.freq_map.remove(self.min_freq);
            }
        }

        self.min_freq = 1;
        let first_list = self.freq_map.get_or_create_mut(1);
        first_list.push_front(Self::pack_data(key, value, 1));
        if let Some(new_node) = first_list.head.clone() {
            self.key_map.put(key, new_node);
        }
    }
}