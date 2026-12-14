use rand::RngExt;
use std::io::{ self, Write };

fn get_guess() -> i32 {
    let mut guess = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut guess).unwrap();
    match guess.trim().parse::<i32>() {
        Ok(guess) => {
            return guess;
        }
        Err(_) => {
            print!("Please re-enter a valid number: ");
            get_guess()
        }
    }
}

pub fn guess() {
    println!("Welcome to Guess Num game <->");
    print!("Please Enter your name: ");
    let mut name = String::new();
    name.clear();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut name).unwrap();
    const MAX_RETRIES: i32 = 5;
    let mut retry_counter: i32 = 0;
    let mut rng = rand::rng();
    let ran_num: i32 = rng.random_range(1..100);
    println!("Hello {}", name);
    let mut ini: bool = true;
    loop {
        if ini {
            println!("You have {} chances to guess the number.", MAX_RETRIES);
        } else {
            println!("you have {} chances remaining.", MAX_RETRIES - retry_counter);
        }
        if retry_counter >= MAX_RETRIES {
            println!("You have run out of guesses.");
            println!("The number was {}.", ran_num);
            break;
        }
        print!("Please enter your guess: ");
        let guess = get_guess();
        if guess > ran_num {
            println!("Hint: Your guess is higher than the target number");
        } else if guess == ran_num {
            println!("Congratulations you go the number");
            break;
        } else {
            println!("Hint: Your guess is Lower than the target number");
        }

        retry_counter += 1;
        ini = false;
    }
}
