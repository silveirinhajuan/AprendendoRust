fn main() {
    let number = 7;

    if number < 5 {
        println!("Condição é true");
    } else {
        println!("Condição é falsa");
    }

    is_not_zero();

    mutiple_conditions();

    conditional_variable();
}

fn is_not_zero() {
    let number = 3;

    if number != 0 {
        println!("O número {number} é diferente de zero")
    }
}

// Lidando com múltiplas condições com 𝒆𝒍𝒔𝒆 𝒊𝒇
fn mutiple_conditions() {
    let number = 7;

    if number % 4 == 0 {
        println!("O número {number} é divisível por 4");
    } else if number % 3 == 0 {
        println!("O número {number} é divisível por 3");
    } else if number % 2 == 0 {
        println!("O número {number} é divisível por 2");
    } else {
        println!("O número {number} não é divisível por 2, 3 ou 4.");
    }
} // algo interessante acontece nesse código: será mostrado apenas o divisor do número que vem primeiro no código.
// Por exemplo, se number = 6, teremos que é divisível por 3, porém 6 também é divisível por 2.

fn conditional_variable() {
    let condition = false;
    let number = if condition { 5 } else { 6 };

    println!("O valor do número é: {number}");
}
