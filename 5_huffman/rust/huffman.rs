use crate::avl;
use std::io::{self, Read};

#[derive(Clone, Copy, Default)]
pub struct HuffCode {
    pub bits_low: u128,
    pub bits_high: u128,
    pub len: u8,
}

impl HuffCode {
    pub fn push(&mut self, bit: bool) {
        let idx = self.len;
        if idx < 128 {
            if bit {
                self.bits_low |= 1u128 << idx;
            } else {
                self.bits_low &= !(1u128 << idx);
            }
        } else {
            let h_idx = idx - 128;
            if bit {
                self.bits_high |= 1u128 << h_idx;
            } else {
                self.bits_high &= !(1u128 << h_idx);
            }
        }
        self.len += 1;
    }

    pub fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
    }

    pub fn get(&self, idx: u8) -> bool {
        if idx < 128 {
            ((self.bits_low >> idx) & 1) == 1
        } else {
            ((self.bits_high >> (idx - 128)) & 1) == 1
        }
    }
}

pub struct ByteNode {
    pub byte: u8,
    pub next: Option<Box<ByteNode>>,
}

pub struct BitChunk {
    pub bits: u64,
    pub len: u8,
    pub next: Option<Box<BitChunk>>,
}

pub struct HuffNode {
    pub symbol: u8,
    pub freq: u64,
    pub left: Option<Box<HuffNode>>,
    pub right: Option<Box<HuffNode>>,
}

pub fn read_input_list() -> (Option<Box<ByteNode>>, usize) {
    let mut head: Option<Box<ByteNode>> = None;
    let mut tail: *mut Option<Box<ByteNode>> = &mut head;
    let mut count = 0;

    let stdin = io::stdin();
    for b in stdin.lock().bytes().flatten() {
        if b == b'\n' {
            break;
        }
        if b == b'\r' {
            continue;
        }
        let new_node = Box::new(ByteNode {
            byte: b,
            next: None,
        });
        unsafe {
            *tail = Some(new_node);
            if let Some(ref mut node) = *tail {
                tail = &mut node.next;
            }
        }
        count += 1;
    }

    (head, count)
}

pub fn build_freq_dictionary(mut curr: &Option<Box<ByteNode>>) -> Option<Box<avl::Node>> {
    let mut dict_root = None;
    while let Some(node) = curr {
        dict_root = avl::insert(dict_root, node.byte as u64, None);
        curr = &node.next;
    }
    dict_root
}

fn pop_que_from_dict(
    dict_node: &Option<Box<avl::Node>>,
    pq_root: &mut Option<Box<avl::Node>>,
    next_id: &mut u32,
) {
    let n = match dict_node {
        Some(n) => n,
        None => return,
    };

    pop_que_from_dict(&n.left, pq_root, next_id);

    let sym = n.key as u8;
    let leaf = Box::new(HuffNode {
        symbol: sym,
        freq: n.freq,
        left: None,
        right: None,
    });

    let composite_key = (n.freq << 32) | (*next_id as u64);
    *next_id += 1;
    *pq_root = avl::insert(pq_root.take(), composite_key, Some(leaf));

    pop_que_from_dict(&n.right, pq_root, next_id);
}

pub fn build_huffman_tree(dict_root: &Option<Box<avl::Node>>) -> Option<Box<HuffNode>> {
    if dict_root.is_none() {
        return None;
    }

    let mut pq_root = None;
    let mut next_id: u32 = 0;
    pop_que_from_dict(dict_root, &mut pq_root, &mut next_id);
    let mut pq_size = next_id as usize;

    while pq_size > 1 {
        let min1_key = avl::find_min(pq_root.as_ref().unwrap()).key;
        let left = avl::search_mut(&mut pq_root, min1_key)
            .unwrap()
            .huff_payload
            .take()
            .unwrap();
        pq_root = avl::remove(pq_root, min1_key);
        pq_size -= 1;

        let min2_key = avl::find_min(pq_root.as_ref().unwrap()).key;
        let right = avl::search_mut(&mut pq_root, min2_key)
            .unwrap()
            .huff_payload
            .take()
            .unwrap();
        pq_root = avl::remove(pq_root, min2_key);
        pq_size -= 1;

        let parent = Box::new(HuffNode {
            symbol: 0,
            freq: left.freq + right.freq,
            left: Some(left),
            right: Some(right),
        });
        let composite_key = (parent.freq << 32) | (next_id as u64);
        next_id += 1;
        pq_root = avl::insert(pq_root, composite_key, Some(parent));
        pq_size += 1;
    }

    let mut huff_root = None;
    if let Some(ref min_node) = pq_root {
        let min_key = avl::find_min(min_node).key;
        if let Some(node) = avl::search_mut(&mut pq_root, min_key) {
            huff_root = node.huff_payload.take();
        }
    }
    huff_root
}

pub fn assign_codes(
    huff_node: &Option<Box<HuffNode>>,
    dict_root: &mut Option<Box<avl::Node>>,
    path: &mut HuffCode,
) {
    let n = match huff_node {
        Some(n) => n,
        None => return,
    };

    if n.left.is_none() && n.right.is_none() {
        if let Some(entry) = avl::search_mut(dict_root, n.symbol as u64) {
            if path.len == 0 {
                let mut single_bit = HuffCode::default();
                single_bit.push(false);
                entry.code = single_bit;
            } else {
                entry.code = *path;
            }
        }
        return;
    }

    path.push(false);
    assign_codes(&n.left, dict_root, path);
    path.pop();

    path.push(true);
    assign_codes(&n.right, dict_root, path);
    path.pop();
}

fn print_table_rows(dict_node: &Option<Box<avl::Node>>) {
    let n = match dict_node {
        Some(n) => n,
        None => return,
    };

    print_table_rows(&n.left);

    let sym = n.key as u8 as char;
    let mut label_buf = [0u8; 16];
    let sym_label = match sym {
        ' ' => "' ' (space)",
        '\t' => "'\\t'",
        _ => {
            label_buf[0] = b'\'';
            let char_len = sym.encode_utf8(&mut label_buf[1..]).len();
            label_buf[1 + char_len] = b'\'';
            std::str::from_utf8(&label_buf[..2 + char_len]).unwrap_or("'?'")
        }
    };

    let mut code_buf = [b' '; 256];
    let code_len = n.code.len as usize;
    for i in 0..n.code.len {
        code_buf[i as usize] = if n.code.get(i) { b'1' } else { b'0' };
    }
    let code_str = std::str::from_utf8(&code_buf[..code_len]).unwrap_or("");

    println!("| {:<12}| {:<10}| {:<16}|", sym_label, n.freq, code_str);

    print_table_rows(&n.right);
}

pub fn print_code_table(dict_root: &Option<Box<avl::Node>>) {
    println!("\n+-------------+-----------+-----------------+");
    println!("| Символ      | Частота   | Код Хаффмана    |");
    println!("+-------------+-----------+-----------------+");
    print_table_rows(dict_root);
    println!("+-------------+-----------+-----------------+\n");
}

pub fn encode(
    mut curr: &Option<Box<ByteNode>>,
    dict_root: &Option<Box<avl::Node>>,
) -> (Option<Box<BitChunk>>, usize) {
    let mut head: Option<Box<BitChunk>> = None;
    let mut tail: *mut Option<Box<BitChunk>> = &mut head;
    let mut total_bits = 0;

    let mut current_chunk = Box::new(BitChunk {
        bits: 0,
        len: 0,
        next: None,
    });

    while let Some(b_node) = curr {
        if let Some(entry) = avl::search(dict_root, b_node.byte as u64) {
            for i in 0..entry.code.len {
                let bit = entry.code.get(i);
                if bit {
                    current_chunk.bits |= 1u64 << current_chunk.len;
                }
                current_chunk.len += 1;
                total_bits += 1;

                if current_chunk.len == 64 {
                    unsafe {
                        *tail = Some(current_chunk);
                        if let Some(ref mut node) = *tail {
                            tail = &mut node.next;
                        }
                    }
                    current_chunk = Box::new(BitChunk {
                        bits: 0,
                        len: 0,
                        next: None,
                    });
                }
            }
        }
        curr = &b_node.next;
    }

    if current_chunk.len > 0 {
        unsafe {
            *tail = Some(current_chunk);
        }
    }

    (head, total_bits)
}

pub fn decode(
    mut chunk_opt: &Option<Box<BitChunk>>,
    huff_root: &Option<Box<HuffNode>>,
) -> Option<Box<ByteNode>> {
    let root = huff_root.as_ref()?;
    if chunk_opt.is_none() {
        return None;
    }

    let mut head: Option<Box<ByteNode>> = None;
    let mut tail: *mut Option<Box<ByteNode>> = &mut head;

    let is_single_symbol = root.left.is_none() && root.right.is_none();
    let mut curr = root;

    while let Some(chunk) = chunk_opt {
        for i in 0..chunk.len {
            if is_single_symbol {
                let new_node = Box::new(ByteNode {
                    byte: root.symbol,
                    next: None,
                });
                unsafe {
                    *tail = Some(new_node);
                    if let Some(ref mut node) = *tail {
                        tail = &mut node.next;
                    }
                }
                continue;
            }

            let bit = ((chunk.bits >> i) & 1) == 1;
            curr = if bit {
                curr.right.as_ref().unwrap()
            } else {
                curr.left.as_ref().unwrap()
            };

            if curr.left.is_none() && curr.right.is_none() {
                let new_node = Box::new(ByteNode {
                    byte: curr.symbol,
                    next: None,
                });
                unsafe {
                    *tail = Some(new_node);
                    if let Some(ref mut node) = *tail {
                        tail = &mut node.next;
                    }
                }
                curr = root;
            }
        }
        chunk_opt = &chunk.next;
    }

    head
}