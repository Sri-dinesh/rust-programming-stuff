// Week 5 - Experiment 9: Different ways of creating iterators
// Run with Cargo:  cargo run --bin ex09_iterators
// Run with rustc:  rustc week5/ex09_iterators.rs -o /tmp/ex09 && /tmp/ex09

// 5. A custom iterator: a struct that implements the Iterator trait.
//    (Defined at top level - `impl` blocks belong outside fn main.)
struct Counter {
    count: u32,
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    // 1. Creating an iterator using an array
    let array = [1, 2, 3, 4, 5];
    let array_iter = array.iter();
    println!("Array Iterator:");
    for &num in array_iter {
        println!("{}", num);
    }

    // 2. Creating an iterator using a range.
    //    A range *is* an iterator (RangeInclusive implements Iterator),
    //    so it is used directly / via into_iter() - ranges have no .iter().
    let range_iter = (1..=5).into_iter(); // Inclusive range 1..=5
    println!("\nRange Iterator:");
    for num in range_iter {
        println!("{}", num);
    }

    // 3. Creating an iterator using a vector
    let vector = vec![6, 7, 8, 9, 10];
    let vector_iter = vector.iter();
    println!("\nVector Iterator:");
    for &num in vector_iter {
        println!("{}", num);
    }

    // 4. Creating an iterator with a map operation (adapter)
    let squares_iter = (1..=5).map(|x| x * x);
    println!("\nIterator with Map Operation:");
    for num in squares_iter {
        println!("{}", num);
    }

    // Bonus adapter: filter only the even numbers
    let evens_iter = (1..=10).filter(|x| x % 2 == 0);
    println!("\nIterator with Filter Operation (evens):");
    for num in evens_iter {
        println!("{}", num);
    }

    // 5. Creating a custom iterator
    let counter = Counter { count: 0 };
    println!("\nCustom Iterator:");
    for num in counter {
        println!("{}", num);
    }
}
