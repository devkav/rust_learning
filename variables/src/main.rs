use std::io::stdin;

const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}")
    }

    println!("The value of x is: {x}");

    println!("The number of seconds in three hours is: {THREE_HOURS_IN_SECONDS}");

    let spaces = "   ";
    let spaces = spaces.len();

    println!("Num spaces: {spaces}");

    let guess: u32 = "42".parse().expect("Not a number!");
    println!("Guess: {guess}");

    let my_decimal = 17_632;
    let my_binary: u8 = 0b0100_1111;
    println!("Decimal: {my_decimal}\nBinary: {my_binary}");


    // Test overflow error below.
    // Enter 255
    let mut input = String::new();

    stdin()
        .read_line(&mut input)
        .expect("Something went wrong!");

    let mut num: u8 = input
        .trim()
        .parse()
        .expect("Not a number!");

    println!("Num: {num}");
    num += 1;
    println!("Num: {num}");

    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("{x}, {y}, {z}");

    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;
    println!("{five_hundred}, {six_point_four}, {one}");

    let _a: [i32; 5] = [1, 2, 3, 4, 5];
    let b = [3; 5];

    let first = b[0];
    let last = b[4];

    println!("{first}, {last}");
}
