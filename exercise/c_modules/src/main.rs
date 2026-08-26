// use animal::FIRST;
// use animal::SECOND;
// use animal::THIRD;

// use animal::sound::{dog, cat, fox};
// use animal::sound::tame::{dog, cat};
// use animal::sound::wild::fox;
use animal::prelude::*;

fn main() {
    print!("Listening to animal {}: ", FIRST);
    sound::tame::dog();

    print!("Listening to animal {}: ", SECOND);
    sound::tame::cat();

    print!("Listening to animal {}: ", THIRD);
    sound::wild::fox();
}
