//! Traits describe shared behaviour. Generics let one function work for many types.

use std::fmt;

pub trait Animal {
    fn name(&self) -> String;

    fn sound(&self) -> String;

    /// A default method that implementors get for free, and may override.
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

pub struct Dog;
pub struct Cat {
    pub name: String,
}

impl Animal for Dog {
    fn name(&self) -> String {
        "Dog".to_string()
    }

    fn sound(&self) -> String {
        "woof".to_string()
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn sound(&self) -> String {
        "meow".to_string()
    }
}

/// A trait bound: `T` can be any type that implements `PartialOrd` and `Copy`.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter().copied();
    let mut largest = iter.next()?;
    for item in iter {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)
}

/// A generic struct with an `impl` block that only exists for some `T`.
pub struct Pair<T> {
    pub left: T,
    pub right: T,
}

impl<T: PartialOrd + fmt::Display> Pair<T> {
    pub fn describe_largest(&self) -> String {
        if self.left >= self.right {
            format!("left ({}) is the largest", self.left)
        } else {
            format!("right ({}) is the largest", self.right)
        }
    }
}

/// Implementing `Display` lets a type be printed with `{}` and gives it `to_string()`.
pub struct Temperature(pub f64);

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

/// `impl Trait` in an argument means "any type that implements it".
fn introduce(animal: &impl Animal) -> String {
    format!("Meet this animal. {}", animal.speak())
}

pub fn run() {
    let cat = Cat {
        name: "Mittens".to_string(),
    };
    println!("{}", introduce(&Dog));
    println!("{}", introduce(&cat));

    // A trait object (`dyn`) allows different types in one collection, at the cost of a dynamic call
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(cat)];
    for animal in &zoo {
        println!("zoo: {}", animal.speak());
    }

    println!("largest number: {:?}", largest(&[3, 9, 2]));
    println!("largest letter: {:?}", largest(&['x', 'b']));
    println!("{}", Pair { left: 4, right: 7 }.describe_largest());
    println!("{}", Temperature(21.456));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_method_uses_the_required_ones() {
        assert_eq!(Dog.speak(), "Dog says woof");
    }

    #[test]
    fn largest_works_for_several_types() {
        assert_eq!(largest(&[1, 5, 3]), Some(5));
        assert_eq!(largest(&[1.5, 0.5]), Some(1.5));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn display_formats_the_temperature() {
        assert_eq!(Temperature(21.456).to_string(), "21.5°C");
    }

    #[test]
    fn pair_names_the_larger_side() {
        assert_eq!(
            Pair { left: 1, right: 2 }.describe_largest(),
            "right (2) is the largest"
        );
    }
}
