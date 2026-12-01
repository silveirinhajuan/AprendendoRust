fn main() {
    let a = [1, 2, 3, 4, 5];

    let months = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];
    
    let b: [i32;5] = [1, 2, 3, 4, 5]; //Explicita a tipagem do array e o tamanho dele.

    let c = [3;5]; // Cria um array de tamanho 5, com todos os elementos iguais a 3.

    println!("O array a é: {a:?}"); // O :? é necessário, pois apenas {} está no modo display, e não no modo debug. O modo debug é necessário para imprimir arrays. Porque arrays não implementam o trait Display, mas implementam o trait Debug.
    println!("O array b é: {b:?}");
    println!("O array c é: {c:?}");
    
    // Acessando elementos do array através de indexação.
    println!("O primeiro mês do ano é {}", months[0]);
    //Não é possível fazer o Display dessa forma, pois o indentificador de variávle {} não ler expressões!
    // println!("O último mês do ano é {months[11]}");
}
