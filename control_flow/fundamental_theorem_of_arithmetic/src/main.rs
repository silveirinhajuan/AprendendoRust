use std::io;

// Ler o número do input do usuário
fn ler_numero() -> u64 {
    loop {
        println!("Digite um número inteiro maior que 1.");

        let mut entrada = String::new();

        io::stdin()
            .read_line(&mut entrada)
            .expect("Falha ao ler a linha.");

        let numero: u64 = entrada.trim().parse().unwrap_or(0);

        if numero > 1 {
            return numero;
        } else {
            println!("Número inválido. Digite um inteiro maior que 1");
        }
    }
}

// Algorítmo de fatoração
fn fatorar(mut n: u64) {
    print!("{} = ", n);

    let mut divisor: u64 = 2;
    let mut primeiro = true;

    while divisor * divisor <= n {
        let mut expoente = 0;

        while n % divisor == 0 {
            n = n / divisor;
            expoente += 1;
        }
        if expoente > 0 {
            if !primeiro {
                print!(" x ");
            }
            primeiro = false;

            if expoente == 1 {
                print!("{}", divisor);
            } else {
                print!("{}^{}", divisor, expoente);
            }
        }

        divisor += 1;
    }

    if n > 1 {
        if !primeiro {
            print!(" x ");
        }
        print!("{}", n);
    }

    println!();
}

fn main() {
    //let numero = ler_numero();
    fatorar(ler_numero());
}
