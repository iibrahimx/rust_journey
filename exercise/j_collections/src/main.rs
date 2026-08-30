fn main() {
    // Here are some String variables to use. There are many ways to create a String!
    let item = String::from("socks");
    let animal = "fox".to_string();
    let container = "box".to_owned();
    let material = "rocks".into(); // .into() works as long as you use the value as a String later

    // 1. Vector creation
    let mut things = vec![item, animal, container, material];
    println!("{:?}", things); 
    println!("{:#?}", things);

    // 2. Vector length
    println!("things has a length of {}", things.len());

    // 3. Indexing
    println!("What does the {} say?", things[1]);

    // 4. Sorting
    things.sort();
    println!("Sorted values: {things:?}");

    // 5. For loop (consuming vector)
    for thing in things {
        println!("{thing}, {thing:?}");
    }

    // Challenge 1
    let mut buffer = vec![0; 1024];

    // Challenge 2
    for i in 0..buffer.len() {
        buffer[i] = i * 2;
    }

    println!("Here's a buffer full of even values: {buffer:?}");
}
