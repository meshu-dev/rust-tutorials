//! Variables, types, functions and control flow.

pub fn run() {
    // Variables are immutable unless marked `mut`
    let language = "Rust";
    let mut count = 1;
    count += 1;
    println!("{language} has been used {count} times");

    // Shadowing makes a new variable with the same name, and may change its type
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces} spaces");

    // Scalar types are explicit when they can't be guessed
    let small: u8 = 255;
    let precise: f64 = 9.81;
    let letter: char = 'R';
    let ready: bool = true;
    println!("{small} {precise} {letter} {ready}");

    // Tuples group values of different types; arrays hold a fixed number of the same type
    let point: (i32, f64) = (10, 2.5);
    let (x, y) = point;
    let days = ["Mon", "Tue", "Wed"];
    println!("x={x} y={y} first day={} of {}", days[0], days.len());

    // `if` is an expression, so it can produce a value
    let size = if count > 1 { "many" } else { "one" };
    println!("size: {size}");

    // Loops: `for` over a range, `while`, and `loop` with a value from `break`
    let mut total = 0;
    for n in 1..=5 {
        total += n;
    }
    let mut countdown = 3;
    while countdown > 0 {
        countdown -= 1;
    }
    let first_square_over_50 = {
        let mut n = 1;
        loop {
            if n * n > 50 {
                break n;
            }
            n += 1;
        }
    };
    println!("total={total} countdown={countdown} first_square_over_50={first_square_over_50}");

    println!(
        "fizzbuzz: {}",
        (1..=15).map(fizzbuzz).collect::<Vec<_>>().join(" ")
    );
}

/// The last expression of a function, without a semicolon, is its return value.
pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizzbuzz_follows_the_rules() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }
}
