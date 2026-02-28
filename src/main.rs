mod calc;

use std::cmp::Ordering;
use std::io;
use std::time::Instant;

use rand::Rng;

// Ferris say Exercise
use ferris_says::say;
use std::io::{BufWriter, stdout};

fn main() {
    // guessing_game();

    let total_xp = calc::lvls_to_xp(50);
    println!("Total XP: {total_xp}");

    let total_lvl = calc::xp_to_lvl(11400);
    println!("Total lvls: {total_lvl}");

    let start = Instant::now();

    let fibonacci_nbr = calc::fibonacci_nbr(50);
    println!("Fibonacci nbr : {fibonacci_nbr}");

    let duration = start.elapsed();

    println!("Time elapsed is: {:?}", duration);

    let total_dps = calc::dps_calc();
    let start_dps = total_dps.0;
    let end_dps = total_dps.1;
    let average_dps = total_dps.2;
    println!("Start DPS : {start_dps}, End DPS : {end_dps}, Average_DPS : {average_dps}");
}

fn guessing_game() {
    // println!("Guess the number!");
    ferris_say(String::from("Guess the number!"));

    let secret_number: u8 = rand::thread_rng().gen_range(1..=100);

    // println!("The secret number is: {secret_number}");

    loop {
        println!("Your guess :");

        let mut guess = String::new();

        io::stdin() // Create a handle to read terminal input
            .read_line(&mut guess) // Read input
            .expect("Failed to read line");

        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }
}

fn ferris_say(message: String) {
    let stdout = stdout();
    // let message = String::from("Hello fellow Rustaceans!");
    let width = message.chars().count();

    let mut writer = BufWriter::new(stdout.lock());
    say(&message, width, &mut writer).unwrap();
}
