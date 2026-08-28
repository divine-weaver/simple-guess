use std::io;
use std::io::Write;
use rand::RngExt;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number");
    let secret_number = rand::rng().random_range(1..=100);

    loop {
    
    print!("Try your luck: ");
        io::stdout().flush().expect("Failed to flush stdout");
    
    let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too cold!"),
            Ordering::Greater => println!("Too hot!"),
            Ordering::Equal => {
                println!("You guessed right!");
                break;
            }
        }
    }
    println!("The secret number is {secret_number}");
}
