use animal::FIRST;
use animal::SECOND;
use animal::THIRD;

// use animal::sound::{dog, cat, fox};
use animal::sound::tame::{dog, cat};
use animal::sound::wild::fox;

fn main() {
    print!("Listening to animal {}: ", FIRST);
    dog();

    print!("Listening to animal {}: ", SECOND);
    cat();

    print!("Listening to animal {}: ", THIRD);
    fox();
}

// Challenge 2
//
// Create an `animal::prelude` module which re-exports all of the constants and functions of the
// library. (A real library would only re-export the most commonly-used items in its prelude.)
//
// Change your `use` statement(s) in main.rs to just `use animal::prelude::*`
//
// Hint: You will need `pub use` to re-export an item, for more details see:
// https://doc.rust-lang.org/reference/items/use-declarations.html#use-visibility
