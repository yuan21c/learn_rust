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

#[test]
fn test_basic_push_pop() {
    let mut q = Queue::new();
    q.push(1);
    q.push(2);
    q.push(3);

    assert_eq!(q.pop(), Some(1));
    assert_eq!(q.pop(), Some(2));
    assert_eq!(q.pop(), Some(3));
    assert_eq!(q.pop(), None);
}

#[test]
fn test_peek() {
    let mut q = Queue::new();
    q.push(10);
    q.push(20);

    assert_eq!(q.peek(), Some(10));
    q.pop();
    assert_eq!(q.peek(), Some(20));
}

#[test]
fn test_empty_queue() {
    let mut q = Queue::new();
    assert_eq!(q.pop(), None);
    assert_eq!(q.peek(), None);
}

#[test]
fn test_drop() {
    let mut q = Queue::new();
    q.push(1);
    q.push(2);
    // Queue should be dropped here and all elements freed
}