use crate::{HuffCode, HuffNode};

pub struct Node {
    pub key: u64,
    pub freq: u64,
    pub code: HuffCode,
    pub huff_payload: Option<Box<HuffNode>>,
    pub height: i32,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    pub fn new(key: u64, payload: Option<Box<HuffNode>>) -> Box<Self> {
        Box::new(Self {
            key,
            freq: 1,
            code: HuffCode::default(),
            huff_payload: payload,
            height: 1,
            left: None,
            right: None,
        })
    }
}

pub fn get_height(node: &Option<Box<Node>>) -> i32 {
    match node {
        Some(n) => n.height,
        None => 0,
    }
}

pub fn get_balance(node: &Option<Box<Node>>) -> i32 {
    match node {
        Some(n) => get_height(&n.left) - get_height(&n.right),
        None => 0,
    }
}

pub fn update_height(node: &mut Box<Node>) {
    let left_h = get_height(&node.left);
    let right_h = get_height(&node.right);
    node.height = 1 + if left_h > right_h { left_h } else { right_h };
}

pub fn find_min(mut node: &Box<Node>) -> &Box<Node> {
    while let Some(ref left) = node.left {
        node = left;
    }
    node
}

pub fn rotate_left(mut x: Box<Node>) -> Box<Node> {
    let mut y = x.right.take().unwrap();
    let t2 = y.left.take();

    x.right = t2;
    update_height(&mut x);

    y.left = Some(x);
    update_height(&mut y);

    y
}

pub fn rotate_right(mut y: Box<Node>) -> Box<Node> {
    let mut x = y.left.take().unwrap();
    let t2 = x.right.take();

    y.left = t2;
    update_height(&mut y);

    x.right = Some(y);
    update_height(&mut x);

    x
}

pub fn balance(mut node: Box<Node>) -> Box<Node> {
    update_height(&mut node);
    let balance_factor = get_height(&node.left) - get_height(&node.right);

    if balance_factor > 1 && get_balance(&node.left) >= 0 {
        return rotate_right(node);
    }
    if balance_factor < -1 && get_balance(&node.right) <= 0 {
        return rotate_left(node);
    }
    if balance_factor > 1 && get_balance(&node.left) < 0 {
        let left = node.left.take().unwrap();
        node.left = Some(rotate_left(left));
        return rotate_right(node);
    }
    if balance_factor < -1 && get_balance(&node.right) > 0 {
        let right = node.right.take().unwrap();
        node.right = Some(rotate_right(right));
        return rotate_left(node);
    }

    node
}

pub fn insert(node: Option<Box<Node>>, key: u64, payload: Option<Box<HuffNode>>) -> Option<Box<Node>> {
    let mut n = match node {
        Some(n) => n,
        None => return Some(Node::new(key, payload)),
    };

    if key < n.key {
        n.left = insert(n.left.take(), key, payload);
    } else if key > n.key {
        n.right = insert(n.right.take(), key, payload);
    } else {
        n.freq += 1;
        return Some(n);
    }

    Some(balance(n))
}

pub fn search<'a>(node: &'a Option<Box<Node>>, key: u64) -> Option<&'a Box<Node>> {
    let n = node.as_ref()?;
    if n.key == key {
        return Some(n);
    }
    if key < n.key {
        search(&n.left, key)
    } else {
        search(&n.right, key)
    }
}

pub fn search_mut<'a>(node: &'a mut Option<Box<Node>>, key: u64) -> Option<&'a mut Box<Node>> {
    let n = node.as_mut()?;
    if n.key == key {
        return Some(n);
    }
    if key < n.key {
        search_mut(&mut n.left, key)
    } else {
        search_mut(&mut n.right, key)
    }
}

fn take_min(node: Option<Box<Node>>) -> (Option<Box<Node>>, Box<Node>) {
    let mut n = node.unwrap();
    if n.left.is_none() {
        let right = n.right.take();
        return (right, n);
    }
    let (new_left, min_node) = take_min(n.left.take());
    n.left = new_left;
    (Some(balance(n)), min_node)
}

pub fn remove(node: Option<Box<Node>>, key: u64) -> Option<Box<Node>> {
    let mut n = node?;

    if key < n.key {
        n.left = remove(n.left.take(), key);
    } else if key > n.key {
        n.right = remove(n.right.take(), key);
    } else {
        if n.left.is_none() {
            return n.right.take();
        } else if n.right.is_none() {
            return n.left.take();
        } else {
            let (new_right, min_node) = take_min(n.right.take());
            n.key = min_node.key;
            n.freq = min_node.freq;
            n.code = min_node.code;
            n.huff_payload = min_node.huff_payload;
            n.right = new_right;
        }
    }

    Some(balance(n))
}