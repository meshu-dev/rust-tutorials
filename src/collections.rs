//! `Vec`, `String`, `HashMap` and `HashSet`.

use std::collections::{HashMap, HashSet};

pub fn run() {
    // Vec: a growable list
    let mut numbers = vec![5, 3, 8];
    numbers.push(1);
    numbers.sort();
    println!("sorted: {numbers:?}, length {}", numbers.len());
    println!("last: {:?}, tenth: {:?}", numbers.last(), numbers.get(10));

    // String owns its text; &str borrows it
    let mut text = String::from("Hello");
    text.push_str(", world");
    println!(
        "{text} has {} chars and {} bytes",
        text.chars().count(),
        text.len()
    );
    println!(
        "upper: {}, replaced: {}",
        text.to_uppercase(),
        text.replace("world", "Rust")
    );

    // HashMap: key/value pairs
    let mut ages: HashMap<&str, u32> = HashMap::new();
    ages.insert("Ada", 36);
    ages.insert("Grace", 45);
    println!(
        "Ada is {:?}, Linus is {:?}",
        ages.get("Ada"),
        ages.get("Linus")
    );

    // The entry API inserts a default only when the key is missing, which makes counting easy
    let counts = word_counts("the cat saw the other cat and the dog");
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("word counts: {sorted:?}");

    // HashSet: unique values
    let unique: HashSet<_> = [1, 2, 2, 3, 3, 3].into_iter().collect();
    println!("{} unique values", unique.len());
}

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_counted() {
        let counts = word_counts("a b a c a b");
        assert_eq!(counts["a"], 3);
        assert_eq!(counts["b"], 2);
        assert_eq!(counts["c"], 1);
        assert_eq!(counts.get("d"), None);
    }
}
