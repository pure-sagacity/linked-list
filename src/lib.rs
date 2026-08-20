struct LinkNode<T> {
    value: T,
    next: Option<Box<LinkNode<T>>>,
}

pub struct LinkedList<T> {
    list: Vec<LinkNode<T>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self { list: vec![] }
    }

    pub fn append(&mut self, new: T) {
        let new_node = LinkNode {
            value: new,
            next: None,
        };

        if let Some(n) = self.list.last_mut() {
            n.next = Some(Box::new(new_node))
        }
    }

    pub fn pop(&mut self) {
        if let Some(s) = self.list.iter_mut().rev().nth(1) {
            s.next = None;
        }

        self.list.pop();
    }
}
