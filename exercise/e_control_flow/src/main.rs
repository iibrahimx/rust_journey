// Silence some warnings so they don't distract from the exercise.
#![allow(unused_mut, unused_variables)]

fn main() {
    // 1. 
    let mut count = 0;
    let mut bunnies = 2;

    loop {
        count +=1;
        bunnies *= 2;
        if bunnies > 500 {
            break;
        }
    }

    println!(
        "Bunnies doubled {} times before there were more than 500",
        count
    );

    // 2. 
    let mut sum = 0;

    for num in 7..=23 {
        sum += num
    }

    println!("The sum is {}", sum);

    // 3.
    let mut fives: Vec<i32> = vec![];
    let mut number = 5;

    while fives.len() < 12 {
        fives.push(number);
        number += 5;
    }

    println!("Here are the first 12 multiples of 5: {:?}", fives);

    // 4.
    let mut total = 0;
    let numbers = vec![0, 1, 2, 3, 4, 5];
    for number in numbers {
        if number == 0 {
            total += 7
        } else if number == 1 || number == 2 {
            total += 30
        } else {
            total -= 5
        }
    }

    println!("The total is {}", total);

    println!("\n================= CHALENGE SECTION =================\n");

    // Challenge: Change the implementation of your answers to #1-#3 as follows:
    //
    // - Change #1 to use `while`
    let mut count1 = 0;
    let mut bunnies1 = 2;

    // while count1 < 10 {
    //     count1 +=1;
    //     bunnies1 = bunnies1 * 2;
    //     if bunnies1 > 500 {
    //         break;
    //     }
    // }

    while bunnies1 <= 500 {
        count1 += 1;
        bunnies1 *= 2;
    }

    println!(
        "Bunnies doubled {} times before there were more than 500",
        count1
    );
    
    // - Change #2 to use `loop`
    let mut sum2 = 0;
    let mut num2 = 7;

    loop {
        if num2 > 23 {
            break;
        }
        sum2 += num2;
        num2 += 1;
    }

    println!("The sum is {}", sum2);

    // - Change #3 to use `for` and a range (multiply the range value by 5 inside your loop before
    let mut fives3: Vec<i32> = vec![];

    for num in 1..=12 {
        fives3.push(num * 5);
    }

    println!("Here are the first 12 multiples of 5: {:?}", fives3);
}
