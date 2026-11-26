pub struct Node {
    pub data: String,
    pub next: Option<Box<Node>>,
}

pub struct Stack {
    pub head: Option<Box<Node>>,
}

impl Stack {
    pub fn new() -> Self {
        Stack { head: None }
    }

    pub fn push(&mut self, value: &str) {
        let new_node = Box::new(Node {
            data: value.to_string(),
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }

    pub fn pop(&mut self) {
        match self.head.take() {
            Some(node) => {
                self.head = node.next;
            }
            None => {
                panic!("Cannot pop from empty stack");
            }
        }
    }

    #[allow(dead_code)]
    pub fn print(&self) {
        print!("Stack: [ ");
        let mut current = self.head.as_deref();
        while let Some(node) = current {
            print!("\"{}\" ", node.data);
            current = node.next.as_deref();
        }
        println!("]");
    }
}