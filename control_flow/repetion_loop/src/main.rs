fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("contador = {count}");
        let mut remaining = 10;

        loop {
            println!("restante= {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("Término da contagem = {count}");
}
