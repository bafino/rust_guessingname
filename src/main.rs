use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");

    
    let secret_number = rand::thread_rng().gen_range(1..=20);
    //let mut found = false;
    
    /*while found == false {
        println!("Please input your guess:");
        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Failed to read line");

        println!("You guessed: {guess}");
        let num_guess: i32 = guess.trim().parse().unwrap();

        if num_guess < secret_number {
            println!("You number was below the secret number.");
        }
        else if num_guess > secret_number {
            println!("You number was above the secret number.");
        }
        else {
            println!("You guessed it right. Bravo!!");
            found = true;
        }
    }*/

    loop {
        println!("Please input your guess:");
        let mut guess = String::new();

        io::stdin().read_line(&mut guess).expect("Failed to read line");

        println!("You guessed: {guess}");
        let num_guess: i32 = guess.trim().parse().unwrap();

        if num_guess < secret_number {
            println!("You number was below the secret number.");
        }
        else if num_guess > secret_number {
            println!("You number was above the secret number.");
        }
        else {
            println!("You guessed it right. Bravo!!");
            break;
            //found = true;
        }
    }
    
}
