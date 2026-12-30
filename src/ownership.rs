//! Ownership: every value has one owner, and is dropped when its owner goes out of scope.

pub fn run() {
    // Assigning a `String` moves it. The old name can't be used afterwards.
    let first = String::from("hello");
    let second = first;
    println!("moved: {second}");

    // `clone` makes a deep copy when two owners are really needed
    let copy = second.clone();
    println!("cloned: {second} and {copy}");

    // Simple types such as integers are `Copy`, so they are never moved
    let a = 5;
    let b = a;
    println!("copied: {a} and {b}");

    // Borrowing with `&` lets a function read a value without taking it
    let length = length_of(&copy);
    println!("'{copy}' is {length} bytes long, and is still usable");

    // `&mut` is an exclusive borrow that can change the value
    let mut greeting = String::from("hello");
    shout(&mut greeting);
    println!("after shout: {greeting}");

    // A slice borrows part of a string or array
    let sentence = "the quick brown fox";
    println!("first word: '{}'", first_word(sentence));

    // Lifetimes say how long a returned reference is valid compared with the inputs
    let longer = longest("short", "a longer one");
    println!("longest: {longer}");
}

fn length_of(text: &str) -> usize {
    text.len()
}

fn shout(text: &mut String) {
    text.push('!');
    *text = text.to_uppercase();
}

pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

/// The returned reference lives as long as the shorter-lived of the two inputs.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_stops_at_the_first_space() {
        assert_eq!(first_word("the quick brown fox"), "the");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn longest_returns_the_longer_text() {
        assert_eq!(longest("ab", "abc"), "abc");
        assert_eq!(longest("abc", "ab"), "abc");
    }

    #[test]
    fn shout_changes_the_string_in_place() {
        let mut text = String::from("hey");
        shout(&mut text);
        assert_eq!(text, "HEY!");
    }
}
