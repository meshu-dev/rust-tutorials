//! Structs, enums and pattern matching.

#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// An associated function, called as `Rectangle::square(2.0)`.
    pub fn square(side: f64) -> Self {
        Self {
            width: side,
            height: side,
        }
    }

    /// A method, called as `rectangle.area()`.
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// Each variant can carry different data.
#[derive(Debug)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle(Rectangle),
    Point,
}

impl Shape {
    pub fn area(&self) -> f64 {
        // `match` must cover every variant, so adding one later is a compile error until it is handled
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle(rectangle) => rectangle.area(),
            Shape::Point => 0.0,
        }
    }
}

pub fn run() {
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };
    println!("{rectangle:?} has area {}", rectangle.area());
    println!("square: {:?}", Rectangle::square(2.0));

    let shapes = [
        Shape::Circle { radius: 1.0 },
        Shape::Rectangle(rectangle),
        Shape::Point,
    ];
    for shape in &shapes {
        println!("{shape:?} -> {:.2}", shape.area());
    }

    // There is no null. `Option` says a value may be missing, and the compiler makes you handle it.
    let names = ["Ada", "Grace"];
    match names.get(5) {
        Some(name) => println!("found {name}"),
        None => println!("no name at index 5"),
    }
    if let Some(name) = names.first() {
        println!("first name: {name}");
    }

    println!("grade for 85: {}", grade(85));
}

/// Match guards and ranges.
pub fn grade(score: u32) -> &'static str {
    match score {
        90..=100 => "A",
        80..=89 => "B",
        s if s < 80 => "C or below",
        _ => "invalid",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_are_calculated_for_every_shape() {
        assert_eq!(Rectangle::square(3.0).area(), 9.0);
        assert_eq!(Shape::Point.area(), 0.0);
        assert!((Shape::Circle { radius: 1.0 }.area() - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn grade_uses_ranges_and_guards() {
        assert_eq!(grade(95), "A");
        assert_eq!(grade(85), "B");
        assert_eq!(grade(10), "C or below");
        assert_eq!(grade(101), "invalid");
    }
}
