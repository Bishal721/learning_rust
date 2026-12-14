
use std::io::{self, Write};

fn read_choice () -> i32{
    let mut choice = String::new();
    choice.clear();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut choice).unwrap();
    match choice.trim().parse::<i32>(){
        Ok(choice) => return choice,
        Err(_) => {print!("Please re-enter a valid number: ");
         read_choice()}
    }
}

fn read_number(prompt: &str) -> f32 {
    loop {
        let mut input = String::new();

        print!("{}", prompt);
        io::stdout().flush().unwrap();

        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<f32>() {
            Ok(number) => return number,
            Err(_) => println!("Invalid input! Enter a valid number."),
        }
    }
}

fn add () -> f32 {
    let num1 = read_number("Enter number 1: ");
    let num2 = read_number("Enter number 2: ");

    num1 + num2
}
fn sub () -> f32 {
    let num1 = read_number("Enter number 1: ");
    let num2 = read_number("Enter number 2: ");

    num1 - num2
}
fn mul () -> f32 {
    let num1 = read_number("Enter number 1: ");
    let num2 = read_number("Enter number 2: ");

    num1 * num2
}
fn div () -> f32 {
    let num1 = read_number("Enter number 1: ");
    let num2 = read_number("Enter number 2: ");

    if num2 <= 0.00 {
        println!("Number cannot be divided by {}", num2)
    }
    num1 / num2
}
pub fn calculator() {
    loop {
        println!("==================CLI-CALCULATOR=========================");
        println!("Please select options below: ");
        println!("1: Add");
        println!("2: Subract");
        println!("3: Multiply");
        println!("4: Divide");
        println!("5: Exit");
        print!("Enter your choice: ");
        let choice = read_choice();
        match choice {
            1 => {
                let add_value = add ();
                println!("The sum is: {}", add_value);
            }
            2 => {
                let sub_value = sub ();
                println!("The Difference is: {}", sub_value);
            }
            3 => {
                let mul_value = mul ();
                println!("The Mul is: {}", mul_value);
            }
            4 => {
                let div_value = div ();
                println!("The div is: {}", div_value);
            }
            5 => { 
                    println!("Exiting...");
                    std::process::exit(0);
                },
            _ => {
                    println!("Invalid choice, Please select number from 1 to 5");
            },
        }
        
    }
}
