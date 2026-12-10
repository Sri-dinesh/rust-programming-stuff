// Week 11 - Experiment 16: Defining, implementing and using a trait
// Run with Cargo:  cargo run --bin ex16_trait
// Run with rustc:  rustc week11/ex16_trait.rs -o /tmp/ex16 && /tmp/ex16

/// Define a trait named `Printable`, with one required method.
trait Printable {
    fn print(&self);
}

/// A shape type.
struct Circle {
    radius: f64,
}

/// Implement `Printable` for `Circle`.
impl Printable for Circle {
    fn print(&self) {
        println!("Circle with radius: {}", self.radius);
    }
}

/// Another shape type.
struct Rectangle {
    width: f64,
    height: f64,
}

/// Implement `Printable` for `Rectangle` - same method name, own behaviour.
impl Printable for Rectangle {
    fn print(&self) {
        println!(
            "Rectangle with width: {} and height: {}",
            self.width, self.height
        );
    }
}

/// Generic function: works for ANY type that implements `Printable`.
fn print_shape<T: Printable>(shape: T) {
    shape.print();
}

fn main() {
    let circle = Circle { radius: 5.0 };
    let rectangle = Rectangle {
        width: 3.0,
        height: 4.0,
    };

    // Call the method directly on each type (each uses its own impl)
    circle.print();
    rectangle.print();

    // Use the generic function without knowing the concrete type
    print_shape(circle); // ownership moves into print_shape
    print_shape(rectangle);
}
