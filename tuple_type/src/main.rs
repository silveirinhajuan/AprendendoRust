fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    println!("O valor da tupla só consegue ser expresso se utilziado :?, ou seja, a tupla é {tup:?}");

    let (x, y, z) = tup;

    println!("Os valores separados são: {x}, {y} e {z}");

    println!("Também é possível acessar os valores da tupla através de indexação, por exemplo, o valor do primeiro elemento é {}", tup.0);
}
