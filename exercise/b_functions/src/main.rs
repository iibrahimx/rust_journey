// Silence some warnings so they don't distract from the exercise.
#![allow(unused_variables)]

fn main() {
    let number: f64 = 3.989;

    let number: i32 = convert_to_integer(number);
    inspect_integer(number);

    let answer: i32 = 42;
    println!("The answer is {}", answer);

    let sum: i32 = add(number, answer);
    println!("{} + {} = {}", number, answer, sum);

    let countdown: i32;
    if answer < 100 {
        countdown = 10;
    } else {
        println!("The answer is clearly wrong.");
        countdown = 0;
    }
    println!("The countdown begins at {}", countdown);
}

fn inspect_integer(x: i32) {
    println!("The integer is {}", x);
}

fn add(a: i32, b:i32) -> i32 {
    a + b
}

// Challenge: A "tail expression" is when the last expression in a block does not end with a
// semicolon, making it the value of the block.

fn convert_to_integer(num: f64) -> i32 {
    num.round() as i32
}
