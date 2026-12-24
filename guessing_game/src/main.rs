use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    // `rand::rng()` gives us a thread-local random number generator.
    // `random_range(1..=100)` returns a `u32` in the inclusive range 1..=100.
    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // `trim()` removes the trailing newline; `parse()` turns the &str
        // into a u32. If the input isn't a number, we `continue` the loop.
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a number!");
                continue;
            }
        };

        println!("You guessed: {guess}");

        // `Ordering` is an enum with Less, Greater, and Equal variants.
        // Pattern matching lets us react to each possible outcome.
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
