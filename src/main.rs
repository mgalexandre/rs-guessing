use std::{cmp::Ordering, io};

fn main() {
    println!("Provide your best guess");
    println!("Input a number between 0 to 100");
    let random_number: u32 = rand::random_range(0..=100);

    loop {
        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("User input error");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&random_number) {
            Ordering::Less => println!("Too low"),
            Ordering::Greater => println!("Too great"),
            Ordering::Equal => {
                println!("You winnnn!!");
                break;
            }
        }
    }
}
