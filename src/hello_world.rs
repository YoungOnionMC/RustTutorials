mod main;

use rand::Rng;

fn main() {

    println!("guess the number");

    let number = rand::rng().random_range(1..10);


    loop {
        println!("input number:");
        let mut guess = String::new();
        std::io::stdin().read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("the secret number is {number}");
        println!("you guessed {guess}");

        match guess.cmp(&number) {
            std::cmp::Ordering::Equal => {
                println!("matches");
                break;
            },
            std::cmp::Ordering::Less => println!("too small"),
            std::cmp::Ordering::Greater => println!("too big"),
        }
    }
}
