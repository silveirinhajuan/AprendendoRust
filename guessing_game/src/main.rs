use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
	println!("Chute um númmero!");

	let secret_number = rand::rng().random_range(1..=100);

	println!("O número secreto é {secret_number}.");

    loop {

        println!("Por favor, digite seu chute!");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Falha ao ler a linha");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Por favor, digite um número válido!");
                continue;
            }
        };
        
        println!("Você chutou: {guess}!");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Menor que o número secreto!"),
            Ordering::Greater => println!("Maior que o número secreto!"),
            Ordering::Equal => {
                println!("Você acertou!");
                break;
            },
        }
    }
}
