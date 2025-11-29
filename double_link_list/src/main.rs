// Double link list 

// this allows navigation in both forward and backward directions

use std::{cell::RefCell, rc::Rc};

#[derive(Debug)]

struct Double_Linklist {
    head: Pointer,
    tail: Pointer,
}

#[derive(Debug)]
struct Node {
    element: i32,
    next: Pointer,
    prev: Pointer,
}

type Pointer = Option<Rc<RefCell<Node>>>;

impl Double_Linklist{
    fn new () -> Self {
        Double_Linklist {
            head: None,
            tail: None,
        }
    }

    fn add(&mut self, element:i32) {
        let new_head = Node::new(element);
   
        match self.head.take() {
            Some(old_head) => {
                old_head.borrow_mut().prev = Some(new_head.clone());
                new_head.borrow_mut().next = Some(old_head.clone());
                self.head = Some(new_head);
            }
            None => {
                self.tail = Some(new_head.clone());
                self.head = Some(new_head);
            }
        }
    }
    fn remove(&mut self) -> Option<i32> {
        if self.head.is_none() {
        println!("List is empty, so we cannot remove any element");
        None
        } else {
            let removed_value = self.head.as_ref().unwrap().borrow().element;

            self.head.take()
            .map(|old_head| match old_head.borrow_mut().next.take() {
                Some(new_head) => {
                    new_head.borrow_mut().prev = None;
                    self.head = Some(new_head);
                    self.head.clone()
                }
                None => {
                    self.tail = None;
                    println!("List is now empty after removing the element");
                    None
                }
            });
            Some(removed_value)
        }
    }

    fn print(&self) {
        let mut traversal = self.head.clone();
            while !traversal.is_none() {
                println!("{}", traversal.as_ref().unwrap().borrow().element);
                traversal = traversal.unwrap().borrow().next.clone();
            }
    }
}

impl Node {
    fn new(element: i32) -> Rc<RefCell<Node>> {
        Rc::new(RefCell::new(Node {
            element: element,
            next: None,
            prev: None,
        }))

    }
}

fn main() {
let mut dll = Double_Linklist::new();
dll.add(10);
dll.add(20);
dll.add(30);


dll.print();
dll.remove();
println!("After Removal");
dll.print();
   
}
