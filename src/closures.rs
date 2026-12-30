//! Closures and iterators. Iterators are lazy: nothing happens until something consumes them.

pub fn run() {
    // A closure is an unnamed function that can use variables from where it is written
    let threshold = 3;
    let is_big = |n: &i32| *n > threshold;
    println!("is 5 big? {}", is_big(&5));

    let numbers = [1, 2, 3, 4, 5, 6];

    let squares: Vec<i32> = numbers.iter().map(|n| n * n).collect();
    let evens: Vec<&i32> = numbers.iter().filter(|n| *n % 2 == 0).collect();
    let sum: i32 = numbers.iter().sum();
    let product: i32 = numbers.iter().product();
    println!("squares {squares:?}, evens {evens:?}, sum {sum}, product {product}");

    // `fold` carries a value through the items, here building a string
    let digits = numbers
        .iter()
        .fold(String::new(), |acc, n| format!("{acc}{n}"));
    println!("digits: {digits}");

    // Adapters chain, and nothing runs until `collect`, `sum` or a `for` loop consumes the result
    let result: Vec<String> = numbers
        .iter()
        .filter(|n| **n > 2)
        .map(|n| format!("#{n}"))
        .take(3)
        .collect();
    println!("chained: {result:?}");

    println!(
        "any > 5: {}, all > 0: {}",
        numbers.iter().any(|n| *n > 5),
        numbers.iter().all(|n| *n > 0)
    );
    println!("position of 4: {:?}", numbers.iter().position(|n| *n == 4));

    // zip, enumerate and rev
    let names = ["Ada", "Grace"];
    for (index, (name, score)) in names.iter().zip([90, 85]).enumerate() {
        println!("{index}: {name} scored {score}");
    }
    println!("reversed: {:?}", numbers.iter().rev().collect::<Vec<_>>());

    // A function can return a closure
    let add_five = make_adder(5);
    println!("add_five(10) = {}", add_five(10));
    println!("sum of odd squares up to 5: {}", sum_of_odd_squares(5));
}

pub fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |n| n + amount
}

/// The sum of the squares of the odd numbers up to `limit`.
pub fn sum_of_odd_squares(limit: u32) -> u32 {
    (1..=limit).filter(|n| n % 2 == 1).map(|n| n * n).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adder_remembers_its_amount() {
        assert_eq!(make_adder(5)(10), 15);
    }

    #[test]
    fn odd_squares_are_added_up() {
        // 1 + 9 + 25
        assert_eq!(sum_of_odd_squares(5), 35);
        assert_eq!(sum_of_odd_squares(0), 0);
    }
}
