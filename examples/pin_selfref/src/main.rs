use std::pin::Pin;
use std::marker::PhantomPinned;

struct SelfRef {
    text: String,
    ptr_to_text: *const String,
    _marker: PhantomPinned, // 使 SelfRef 成为 !Unpin
}

impl SelfRef {
    fn new(text: String) -> Pin<Box<Self>> {
        let mut boxed = Box::pin(SelfRef {
            text,
            ptr_to_text: std::ptr::null(),
            _marker: PhantomPinned,
        });

        let text_ptr = &boxed.text as *const String;
        unsafe {
            boxed.as_mut().get_unchecked_mut().ptr_to_text = text_ptr;
        }

        boxed
    }

    fn get_text(&self) -> &str {
        &self.text
    }

    fn get_ptr_text(&self) -> &str {
        unsafe { &*self.ptr_to_text }
    }
}

fn main() {
    let s = SelfRef::new(String::from("hello"));
    println!("{}", s.get_text());      // hello
    println!("{}", s.get_ptr_text());  // hello
}