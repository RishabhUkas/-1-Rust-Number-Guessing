# -1-Rust-Number-Guessing
My first step into Rust Programming.

This is my first Rust program, where I learned and practiced the basics of the Rust programming language by creating a simple Number Guessing Game.

While building this project, I explored several important Rust concepts:

Variables and Shadowing — Reusing the same variable name with a new value or type.
Match Expressions — Similar to switch in other languages, used here to compare the guessed number with the secret number.
Loops — Using infinite loop until the correct number is guessed.
Error Handling — Using .expect() to handle potential input errors.
Packages & Crates — Adding external dependencies like rand for random number generation.
Cargo — Managing Rust projects (build, run, and dependency management).
🚀 How It Works
The program randomly selects a secret number between 1 and 100.
The user is prompted to guess the number.
The program compares the guess with the secret number using match:
Ordering::Less → “Too less!”
Ordering::Greater → “Too big!”
Ordering::Equal → “You guessed it right!”
The loop continues until the user guesses correctly.
Finally, it displays the total number of attempts taken.
📦 Dependencies
This project uses the rand crate for random number generation.

Add it to your Cargo.toml:

[dependencies]
rand = "0.9"

Thanks to Rust's Official Guide: which helped me to go through this program easily!
link: https://doc.rust-lang.org/stable/book/ch02-00-guessing-game-tutorial.html
