use std::io;
fn main() {
    println!("guese the numbers!");
    println!("Please input your guess.");

    let mut guess = String::new();


    io::stdin().read_line(&mut guess).expect("Failed to read line ")

    printline!("you guessed :{guess}")
}