use std::ptr::null_mut;

/// Node in the queue.
/// 
/// # Safety
/// - `next` must be either null or point to a valid `Node` allocated by `Box::new`
/// - The node must not be accessed after being popped and dropped
struct Node {
    elem: i32,
    next: *mut Node,
}

/// A thread-unsafe queue implemented with raw pointers.
/// 
/// # Safety Invariants
/// - `head` and `tail` are either null or point to valid `Node` allocations
/// - The linked list from `head` to `tail` is well-formed (no cycles, proper termination)
/// - All nodes are allocated via `Box::new` and deallocated via `Box::from_raw`
/// - The queue is not thread-safe; external synchronization required for concurrent access
struct Queue {
    head: *mut Node,
    tail: *mut Node,
}

impl Queue {
    /// Creates a new empty queue.
    fn new() -> Self {
        Queue {
            head: null_mut(),
            tail: null_mut(),
        }
    }

    /// Pushes an element to the back of the queue.
    /// 
    /// # Safety
    /// - `self.tail` is either null or points to a valid Node
    /// - No other references to the tail node exist during this mutation
    /// - The new node is properly allocated and initialized
    fn push(&mut self, elem: i32) {
        let new_tail = Box::into_raw(Box::new(Node {
            elem,
            next: null_mut(),
        }));

        // Safety: self.tail is either null or points to a valid Node.
        // We have exclusive access to the queue (&mut self), so no aliasing.
        if !self.tail.is_null() {
            unsafe {
                (*self.tail).next = new_tail;
            }
        } else {
            self.head = new_tail;
        }
        self.tail = new_tail;
    }

    /// Pops an element from the front of the queue.
    /// 
    /// # Safety
    /// - `self.head` is non-null (checked before)
    /// - `self.head` points to a valid Node allocated by Box::new
    /// - We take ownership of the node via Box::from_raw and properly update links
    fn pop(&mut self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }

        // Safety: self.head is non-null and points to a valid Box allocation.
        // We take ownership via Box::from_raw, which transfers ownership to us.
        // We then update self.head to the next node, maintaining the invariant.
        unsafe {
            let head = Box::from_raw(self.head);
            self.head = head.next;
            if self.head.is_null() {
                self.tail = null_mut();
            }
            Some(head.elem)
        }
    }

    /// Peeks at the front element without removing it.
    /// 
    /// # Safety
    /// - `self.head` is non-null (checked before)
    /// - `self.head` points to a valid Node
    /// - We only read the element, not modifying the node
    #[allow(dead_code)]
    fn peek(&self) -> Option<i32> {
        if self.head.is_null() {
            return None;
        }
        // Safety: self.head is non-null and points to a valid Node.
        // We only read the element through an immutable reference.
        unsafe { Some((*self.head).elem) }
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        // Safety: pop() safely deallocates each node.
        // The loop terminates because each pop removes one node.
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
