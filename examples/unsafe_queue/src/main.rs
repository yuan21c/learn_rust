use std::ptr::null_mut;

struct Node {
    elem: i32,
    next: *mut Node,
}

struct Queue {
    head: *mut Node,
    tail: *mut Node,
}

impl Queue {
    fn new() -> Self {
        Queue {
            head: null_mut(),
            tail: null_mut(),
        }
    }

    fn push(&mut self, elem: i32) {
        let new_tail = Box::into_raw(Box::new(Node {
            elem,
            next: null_mut(),
        }));

        if !self.tail.is_null() {
            unsafe {
                (*self.tail).next = new_tail;
            }
        } else {
            self.head = new_tail;
        }
        self.tail = new_tail;
    }

    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let head = Box::from_raw(self.head);
            self.head = head.next;
            if self.head.is_null() {
                self.tail = null_mut();
            }
            Some(head.elem)
        }
    }

    #[allow(dead_code)]
    fn peek(&self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }
        unsafe { Some((*self.head).elem) }
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

fn main() {
    let mut q = Queue::new();
    q.push(1);
    q.push(2);
    q.push(3);

    println!("{:?}", q.pop()); // Some(1)
    println!("{:?}", q.pop()); // Some(2)
    println!("{:?}", q.pop()); // Some(3)
    println!("{:?}", q.pop()); // None
}
