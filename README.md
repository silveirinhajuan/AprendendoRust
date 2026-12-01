# Learning Rust

This repository tracks my Rust learning journey. It contains small examples and exercises about the fundamentals of the language, organized into independent projects with Cargo.

## Topics covered

- Compiling and running programs with `rustc` and Cargo
- Variables, mutability, and shadowing
- Numeric operations
- Floating-point types
- Boolean types
- Tuples and destructuring
- Arrays and indexing
- Terminal input and output
- Comparing values and control flow
- External dependencies with the `rand` crate

## Repository structure

| Directory | Content |
|---|---|
| [`hello_world/`](./hello_world/) | First Rust program |
| [`hello_cargo/`](./hello_cargo/) | Initial structure created to practice with Cargo |
| [`variables/`](./variables/) | Variable scope and shadowing |
| [`numeric_operations/`](./numeric_operations/) | Arithmetic operations |
| [`floating-point_types/`](./floating-point_types/) | `f32` and `f64` types |
| [`boolean_type/`](./boolean_type/) | Boolean type |
| [`tuple_type/`](./tuple_type/) | Tuples, destructuring, and indexing |
| [`array_type/`](./array_type/) | Fixed-size arrays |
| [`guessing_game/`](./guessing_game/) | Terminal guessing game |

## Requirements

- Rust installed through [rustup](https://rustup.rs/)
- Cargo, included with a standard Rust installation

Verify the installation:

```bash
rustc --version
cargo --version
```

## Running the examples

### Simple program

For the example that uses only `rustc`:

```bash
cd hello_world
rustc main.rs
./main
```

### Cargo projects

Enter any project in the table and run:

```bash
cd variables
cargo run
```

To compile without running:

```bash
cargo build
```

### Guessing game

The `guessing_game` project uses the `rand` dependency:

```bash
cd guessing_game
cargo run
```

## Highlighted example

The guessing game combines user input, text-to-number conversion, loops, comparisons, and error handling:

```rust
match guess.cmp(&secret_number) {
    Ordering::Less => println!("Smaller than the secret number!"),
    Ordering::Greater => println!("Greater than the secret number!"),
    Ordering::Equal => println!("You guessed it!"),
}
```

## Purpose

This repository is a personal Rust laboratory. The examples are kept simple for easy reference and can be freely modified while studying.
