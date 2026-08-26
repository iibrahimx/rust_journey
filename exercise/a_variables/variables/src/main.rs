// fn main() {
//     let missiles = 8;
//     let ready = 2;
//     println!("Firing {} of my {} missiles...", ready, missiles);
// }

// PART 2
/* 
const STARTING_MISSILE: i32 = 8;
const READY_AMOUNT: i32 = 2;

fn main() {

    let mut missiles = STARTING_MISSILE;
    let ready = READY_AMOUNT;
    println!("Firing {} of my {} missiles...", ready, missiles);

    missiles = missiles - ready;
    println!("{} missiles left, missiles")
}
*/


// EXTRA CHALLENGE
const STARTING_MISSILE: i32 = 8;
const READY_AMOUNT: i32 = 2;

fn main() {

    let (mut missiles, ready) = (STARTING_MISSILE, READY_AMOUNT);
    println!("Firing {} of my {} missiles...", ready, missiles);

    missiles = missiles - ready;
    println!("{} missiles left", missiles)
}