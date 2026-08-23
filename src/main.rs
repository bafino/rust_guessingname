use std::io;

use rand::Rng;
use std::cmp::Ordering;

fn main() {
    // println!("Guess the number!");

    
    // let secret_number = rand::thread_rng().gen_range(1..=20);
    // Example 1:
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
    
    // Example 2:
    /*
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
    }*/

    // Example 3:
    loop {
        println!("Guess the number!");
        let secret_number = rand::thread_rng().gen_range(1..=20);
        loop {
            println!("Please input your guess:");
            let mut guess = String::new();

            io::stdin().read_line(&mut guess).expect("Failed to read line");

            println!("You guessed: {guess}");
            let num_guess: i32 = guess.trim().parse().unwrap();

            match num_guess.cmp(&secret_number){
                Ordering::Less => println!("Too small"),
                Ordering::Greater => println!("Too big"),
                Ordering::Equal => {
                    println!("You win!!");
                    break;
                }
            };
        };
        println!("Do you want to play again (yes/no)");
        let mut play_again = String::new();
        io::stdin().read_line(&mut play_again).unwrap();
        match play_again.trim().to_lowercase().as_str(){
            "yes" => println!("Great!! You said {play_again}"),
            "no" => {
                println!("No biggie!! See you.");
                break;
            }
            _ => {
                println!("Wrong input - exiting");
                break;
            }
        }
       // if ()
    }
}