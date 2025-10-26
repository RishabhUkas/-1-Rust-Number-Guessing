#  My First Rust Program — Number Guessing Game

This is my first Rust program, where I learned and practiced the basics of the Rust programming language by creating a simple **Number Guessing Game**.

---



While building this project, I explored several important Rust concepts:

- **Variables and Shadowing** — Reusing the same variable name with a new value or type.
- **Match Expressions** — Similar to `switch` in other languages, used here to compare the guessed number with the secret number.
- **Loops** — Using infinite `loop` until the correct number is guessed.
- **Error Handling** — Using `.expect()` to handle potential input errors.
- **Packages & Crates** — Adding external dependencies like `rand` for random number generation.
- **Cargo** — Managing Rust projects (build, run, and dependency management).

---

## 🚀 How It Works

1. The program randomly selects a **secret number** between `1` and `100`.
2. The user is prompted to **guess the number**.
3. The program compares the guess with the secret number using `match`:
   - `Ordering::Less` → “Too less!”
   - `Ordering::Greater` → “Too big!”
   - `Ordering::Equal` → “You guessed it right!”
4. The loop continues until the user guesses correctly.
5. Finally, it displays the **total number of attempts** taken.

---

## 📦 Dependencies

This project uses the **`rand`** crate for random number generation.

Add it to your `Cargo.toml`:

```toml
[dependencies]
rand = "0.9"

Thanks to Rust's Official Guide: which helped me to go through this program easily!