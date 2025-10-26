use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("----NUMBER GUESSING GAME----");

    let secret_number = rand::rng().random_range(1..=100);

    // println!("Secret Number is {secret_number}");
    let mut count=0;
    loop {
        println!("ENTER A NUMBER TO GUESS: ");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to readline"); // error handling?gue

        let guess: u32 = guess.trim().parse().expect("Enter number");
        /*another guess variable? Rust allows u to use reuse the "guess" variable called SHADOWING;
        .trim() => removes /n when pressing enter;
        .parse() => converts variable from one type to other(Here string->number)  */ 
    
        count=count+1;

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too less!"),
            Ordering::Greater => println!("Too Big!"),
            Ordering::Equal => {
                println!("Yatttaaaa!...You Guessed it Right...!");
                break; //EXITS loop after correct guess;
            }
        }
    }
    
    println!("You guessed in {count} attempts!");
    // println!("Your Guess is: {guess}"); 
}
