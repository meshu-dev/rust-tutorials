//! A tour of Rust, one small module per topic. Run it with `cargo run`, and the examples' tests with `cargo test`.
//!
//! Read the modules in this order: each one builds on the ones before it.

mod basics;
mod closures;
mod collections;
mod concurrency;
mod errors;
mod ownership;
mod traits;
mod types;

fn main() {
    println!("Hello, Rust!");

    section("1. Basics: variables, types, control flow", basics::run);
    section("2. Ownership, borrowing and lifetimes", ownership::run);
    section("3. Structs, enums and pattern matching", types::run);
    section("4. Traits and generics", traits::run);
    section("5. Error handling", errors::run);
    section("6. Collections and strings", collections::run);
    section("7. Closures and iterators", closures::run);
    section("8. Concurrency", concurrency::run);
}

/// Prints a heading, then runs one example.
fn section(title: &str, example: fn()) {
    println!("\n=== {title} ===");
    example();
}
