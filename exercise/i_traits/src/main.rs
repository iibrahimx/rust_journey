// Silence some warnings so they don't distract from the exercise.
#![allow(dead_code)]

// 1a.
trait Colorful {
    fn color(&self) -> String;
}

struct Hat {
    size: i32,
}

// 1b.
impl Colorful for Hat {
    fn color(&self) -> String {
        match self.size {
            0..=5 => "red".to_string(),
            6 | 7 => "green".to_string(),
            _ => "blue".to_string(),
        }
    }
}

// 2.
impl Colorful for i32 {
    fn color(&self) -> String {
        if self.is_even() {
            "orange".to_string()
        } else {
            "purple".to_string()
        }
    }
}
// 3.
trait EvenOdd {
    fn is_even(&self) -> bool;
}

impl EvenOdd for i32 {
    fn is_even(&self) -> bool {
        self % 2 == 0
    }
}

fn main() {
    // 1c. Test hats
    let small_hat = Hat { size: 2 };
    let medium_hat = Hat { size: 7 };
    let large_hat = Hat { size: 100 };
    describe_three_hats(&small_hat, &medium_hat, &large_hat);

    // 2. Test i32 trait method calls directly on numbers
    println!("4 is {}", 4.color());
    println!("5 is {}", 5.color());

    // Challenge test
    fortune(small_hat);
    fortune(2);
}

fn fortune<T: Colorful>(item: T) {
    println!("The color I see in your future is: {}", item.color());
}

// A function used by some provided code.
fn describe_three_hats(hat1: &Hat, hat2: &Hat, hat3: &Hat) {
    for hat in [hat1, hat2, hat3] {
        let largeness = if hat.size < 3 {
            "small"
        } else if hat.size < 9 {
            "medium"
        } else {
            "large"
        };
        println!("The {} hat is {}", largeness, hat.color());
    }
}
