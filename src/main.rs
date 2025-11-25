use std::ops::Add;

fn main() {
    // this is comment
    /***
        this is
        multi line comment
     */

    println!("main!");

    let str = String::from("This is a string");

    println!("{}", str);

    let b = 5;

    let a = if b < 5 {5} else {6};

    let x = fib(10);
    println!("{x}");

    let mut count = 0;
    'count: loop {
        println!("count = {count}");

        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if (remaining == 9) {
                break;
            }

            if (count == 2) {
                break 'count;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("End count = {}", count);

    let mut new_string = String::from("This is a string2");
    println!("{new_string}");
    print_str(&mut new_string);
    println!("{new_string}");

    let mut borrow_check = String::from("UHHH");
    borrow_once(& mut borrow_check);
    println!("{borrow_check} from main");

    let mut slice : &[i32];
    {
        let main_int = [6; 5];
        slice = &main_int[0..3];
        println!("{}", slice[2]);
    }

    let a_rect = Rect::new(30, 50);
    println!("{}", a_rect.area())
}

fn borrow_once(x: &mut String) {
    let b = x;
    borrow_twice(b);
    println!("{b} from once");
}

fn borrow_twice(x: &mut String) {
    println!("{x} from twice");
}

fn fib(x: u32) -> u32 {
    if x == 1 || x == 0 {
        return 1;
    }
    fib(x - 1) + fib(x - 2)
}

fn print_str(x: &mut String) {
    x.push_str(" i'm stuff");
}

struct user {
    username: String,
    email: String,
}

fn makeUser(email: String) -> user {
    user {
        username: String::from("Onion"),
        email: email,
    }
}

struct Rect {
    width: i32,
    height: i32
}

impl Rect {
    fn area(&self) -> i32 {
        self.width * self.height
    }

    fn new(width: i32, height: i32) -> Self {
        Rect { width, height }
    }
}

