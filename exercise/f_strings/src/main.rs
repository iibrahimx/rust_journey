// Silence some warnings so they don't distract from the exercise.
#![allow(unused_mut, unused_assignments)]

// Q. What's the difference between a string literal and a borrowed string slice?
//
// A. A string literal is what is written in your source code. e.g. "this is a string literal",
// while a borrowed strings slice (&str) is the *type* of the string literal. So:
//
//   let my_name: &str = "Nathan";
//
// The variable my_name is a borrowed string slice, initialized by the string literal "Nathan".

fn main() {
    // 1. 

    println!( "\u{2728}" );

    // 2. 

    let mut favorite = String::new();
    favorite = "\u{1f353}".to_string();
    if favorite != "" {
        println!("Everyone's favorite fruit is: {favorite}");
    }

    // 3.

    let saying = "\
        Now\n\
        the time\n\
        for all\n\
        great men";
    println!("{saying}");

    // Challenge: Change the string literal in #3 so that it:
    //
    // - Is a multiline string (uses real newlines instead of newline escape codes)
    // - Is indented properly with the code
    // - Still outputs the exact same text, without any leading spaces
    let saying = "Now \nthe time \nfor all \ngreat men";
    println!("{saying}");
}
