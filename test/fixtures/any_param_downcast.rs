// `T: Any` type parameters: `is::<T>()` / `downcast_ref::<T>()` / `downcast::<T>()` test the value
// against the class the caller passes for `T`; with no turbofish `T` comes from the result's
// type (`fn downcast<T: Any>(self) -> Result<Box<T>, ..> { self.0.downcast() }`); and a struct
// meets `T: Any`.
use std::any::Any;
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
struct Pt { x: i32 }

fn get<T: Any>(v: &dyn Any) -> Option<&T> {
    v.downcast_ref()
}

fn is_a<T: Any>(v: &dyn Any) -> bool {
    v.is::<T>()
}

fn take<T: Any>(b: Box<dyn Any>) -> Result<Box<T>, Box<dyn Any>> {
    b.downcast::<T>()
}

struct Bag { items: Vec<Box<dyn Any>> }

impl Bag {
    fn first_of<T: Any>(&self) -> Option<&T> {
        self.items.iter().find_map(|b| b.downcast_ref::<T>())
    }
    fn count_of<T: Any>(&self) -> usize {
        self.items.iter().filter(|b| b.is::<T>()).count()
    }
}

pub struct B<T: ?Sized>(Box<T>);
impl B<dyn Any> {
    pub fn downcast<T: Any>(self) -> Result<Box<T>, Box<dyn Any>> { self.0.downcast() }
}
impl B<dyn Any + Send> {
    pub fn downcast<T: Any>(self) -> Result<Box<T>, Box<dyn Any + Send>> { self.0.downcast() }
}

fn main() {
    let b: B<dyn Any> = B(Box::new(5u32));
    match b.downcast::<u32>() { Ok(v) => println!("u32 {}", v), Err(_) => println!("no") }
    let b: B<dyn Any> = B(Box::new(String::from("s")));
    match b.downcast::<u32>() { Ok(v) => println!("u32 {}", v), Err(_) => println!("no") }
    let b: B<dyn Any + Send> = B(Box::new(String::from("s")));
    let r: Result<Box<String>, _> = b.downcast();
    println!("{:?}", r.map(|s| *s).ok());
    let a: Box<dyn Any> = Box::new(Pt { x: 3 });
    println!("{:?}", get::<Pt>(a.as_ref()));
    println!("{:?}", get::<String>(a.as_ref()));
    println!("{}", is_a::<u8>(&300u32));
    println!("{}", is_a::<u32>(&300u32));
    println!("{}", is_a::<i8>(&-3i8));
    println!("{}", is_a::<f64>(&1.5f64));
    println!("{}", is_a::<String>(&String::from("s")));
    println!("{}", is_a::<bool>(&true));
    println!("{}", is_a::<Vec<u8>>(&vec![1u8]));
    let m: HashMap<u8, u8> = HashMap::new();
    println!("{}", is_a::<HashMap<u8, u8>>(&m));
    println!("{:?}", take::<String>(Box::new(String::from("hi"))).map(|s| *s).ok());
    println!("{:?}", take::<Pt>(Box::new(5u8)).is_err());
    let bag = Bag { items: vec![Box::new(1u8), Box::new(Pt { x: 9 }), Box::new(String::from("z")), Box::new(Pt { x: 1 })] };
    println!("{:?} {}", bag.first_of::<Pt>(), bag.count_of::<Pt>());
    println!("{:?} {}", bag.first_of::<String>(), bag.count_of::<bool>());
}
