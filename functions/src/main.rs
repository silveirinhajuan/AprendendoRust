fn main() {
    println!("Olá, mundo!");

    another_function(5);

    print_labeled_measurement(23, 'h');

    declaration_of_expressions();

    let y = five();

    println!("O valor da função five() é {y}");

    let m = plus_one(five());

    println!("O valor da função five() aplicada como argumento da função plus_one() é {m}");
}

//Aprendendo a declarar uma função

fn another_function(x: i32) {
    println!("Outra função");

    println!("O valor de x é {x}");
}

//Trabalhando com múltiplos argumentos de funções

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("A medição é: {value}{unit_label}")
}

// Declaração de expressão

fn declaration_of_expressions() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("O valor de y é: {y}")
}

//Funções com valores de retorno
fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
