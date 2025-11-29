
#[derive(Debug)]
 struct LinkedList {
    head: Pointer,
 }

#[derive(Debug)]
struct Node {
    element: i32,

    next: Pointer,
}

type Pointer = Option<Box<Node>>;
// implementation for linked list
 impl LinkedList {
    fn new() -> LinkedList{
        LinkedList { head: None }
    }

    fn add(&mut self, element: i32) {
        // match self.head {
        //     None =>{
        //         let new_node = Some(Box::new(Node{
        //             element: element,
        //             next: None,
        //         }));
        //         self.head = new_node;
        //     }

        //     Some(previous_head ) => {
        //         let new_node = Some(Box::new(Node {
        //             element: element,
        //             next: Some(previous_head),
        //         }));
        //         self.head = new_node;
        //     }
            
        // }

        // fn take<T> (dest: &mut T) -> T

        let previous_head = self.head.take();
        let new_head = Some(Box::new(Node {
            element: element,
            next: previous_head,
        }));
        self.head = new_head;
    }
    fn remove(&mut self) -> Option<i32> {
        match self.head.take() {
            Some(previous_head) =>{
                self.head = previous_head.next;
                Some(previous_head.element)
            }
            None => None,
        }
    }

    fn print(&self) {
        let mut list_traversal = &self.head;
            while !list_traversal.is_none() {
                println!("{:?}", list_traversal.as_ref().unwrap().element);
                list_traversal = &list_traversal.as_ref().unwrap().next;
            }
    }
 }

fn main() {
    let mut list = LinkedList::new();
    list.add(10);
    list.add(20);
    list.add(30);
    list.add(40);

   
    // println!("The value of the LinkedList are: {:?} ", list);
    list.print();

    println!("Removed element: {:?}", list.remove().unwrap());


    
    // single linked list
    // let list = LinkedList {
    //     head: Some(Box::new(Node{
    //         element: 100,
    //         next: Some(Box::new(Node{
    //             element: 200,
    //             next: Some(Box::new(Node{
    //                 element: 300,
    //                 next: None,
    //             })),
    //         })),
    //     })),
    // };

    // println!("{:?}", &list.head);

    // println!("{:?}", &list.head.unwrap().next.unwrap().element);


    
}
