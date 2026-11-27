
use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use rand::Rng;
use std::io::{self, Write};

fn main() -> Result<(), std::io::Error> {
    println!("==========================");
    println!("   PASSWORD GENERATOR");
    println!("==========================");

    print!("Enter password length: ");
    io::stdout().flush()?;

    let mut password_length = String::new();
    io::stdin().read_line(&mut password_length)?;

    let password_length: usize = password_length.trim().parse().unwrap();

    print!("Enter amount of numbers in password: ");
    io::stdout().flush()?;

    let mut numbers_amount = String::new();
    io::stdin().read_line(&mut numbers_amount)?;

    let numbers_amount: usize = numbers_amount.trim().parse().unwrap();

    print!("Enter amount of symbols in password: ");
    io::stdout().flush()?;

    let mut symbols_amount = String::new();
    io::stdin().read_line(&mut symbols_amount)?;

    let symbols_amount: usize = symbols_amount.trim().parse().unwrap();

    if numbers_amount + symbols_amount > password_length {
        println!("Number and symbol count cannot exceed password length!");
        return Ok(());
    }


    let mut password: Vec<char> = Vec::new();

    let characters = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let numbers = "1234567890";
    let symbols = "!@#$%^&*";

    let mut rng = OsRng;

    // Generate random letters
    for _ in 0..password_length - numbers_amount - symbols_amount{
        let random_index = rng.gen_range(0..characters.len());
        let random_character = characters.as_bytes()[random_index] as char;

        password.push(random_character);
    }

    // Generate random numbers
    for _ in 0..numbers_amount{
        let random_index = rng.gen_range(0..numbers.len());
        let random_number = numbers.as_bytes()[random_index] as char;

        password.push(random_number);
    }
    //generate random symbols
    for _ in 0..symbols_amount{
        let random_index = rng.gen_range(0..symbols.len());
        let random_symbol = symbols.as_bytes()[random_index] as char;

        password.push(random_symbol);
    }
    // Shuffle password
    password.shuffle(&mut rng);

    // Convert Vec<char> into String
    let password: String = password.into_iter().collect();

    println!("\nGenerated password:");
    println!("{}", password);

    Ok(())
}
