use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::ptr;

pub struct Array {
    pub data: *mut String,
    pub size: usize,
    pub capacity: usize,
}

impl Array {
    pub fn init(fixed_capacity: usize) -> Self {
        let data = if fixed_capacity == 0 {
            ptr::null_mut()
        } else {
            let layout = Layout::array::<String>(fixed_capacity).expect("Invalid layout");
            unsafe {
                let ptr = alloc(layout) as *mut String;
                if ptr.is_null() {
                    handle_alloc_error(layout);
                }
                ptr
            }
        };

        Self {
            data,
            size: 0,
            capacity: fixed_capacity,
        }
    }

    pub fn push_back(&mut self, value: String) {
        if self.size >= self.capacity {
            panic!("Array overflow: cannot add to full array");
        }
        unsafe {
            ptr::write(self.data.add(self.size), value);
        }
        self.size += 1;
    }

    pub fn get(&self, index: usize) -> String {
        if index >= self.size {
            panic!("Index out of range");
        }
        unsafe { (*self.data.add(index)).clone() }
    }

    #[allow(dead_code)]
    pub fn insert_at(&mut self, index: usize, value: String) {
        if index > self.size {
            panic!("Index out of range");
        }
        if self.size >= self.capacity {
            panic!("Array overflow : cannot insert into full array");
        }

        unsafe {
            ptr::copy(
                self.data.add(index),
                self.data.add(index + 1),
                self.size - index,
            );
            ptr::write(self.data.add(index), value);
        }
        self.size += 1;
    }

    #[allow(dead_code)]
    pub fn remove_at(&mut self, index: usize) {
        if index >= self.size {
            panic!("Index out of range");
        }

        unsafe {
            ptr::drop_in_place(self.data.add(index));
            ptr::copy(
                self.data.add(index + 1),
                self.data.add(index),
                self.size - index - 1,
            );
        }
        self.size -= 1;
    }

    pub fn replace(&mut self, index: usize, value: String) {
        if index >= self.size {
            panic!("Index out of range");
        }
        unsafe {
            *self.data.add(index) = value;
        }
    }

    pub fn length(&self) -> usize {
        self.size
    }

    #[allow(dead_code)]
    pub fn print(&self) {
        print!("[");
        for i in 0..self.size {
            unsafe {
                print!(
                    "\"{}\"{}",
                    *self.data.add(i),
                    if i + 1 < self.size { ", " } else { " " }
                );
            }
        }
        println!("] (size: {}, max_capacity: {})", self.size, self.capacity);
    }
}

impl Drop for Array {
    fn drop(&mut self) {
        if !self.data.is_null() && self.capacity > 0 {
            unsafe {
                for i in 0..self.size {
                    ptr::drop_in_place(self.data.add(i));
                }
                let layout = Layout::array::<String>(self.capacity).unwrap();
                dealloc(self.data as *mut u8, layout);
            }
        }
    }
}