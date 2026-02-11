pub mod iteradores;

pub fn run() {
    println!("\n-- Ciclos --");

    let mut contador = 0;
    loop {
        contador += 1;
        if contador == 3 {
            break;
        }
    }
    println!("loop con break: {contador}");

    let mut n = 0;
    while n < 3 {
        n += 1;
    }
    println!("while: {n}");

    let mut suma = 0;
    for i in 1..=4 {
        suma += i;
    }
    println!("for rango 1..=4: {suma}");

    let items = ["a", "b", "c"];
    for (i, valor) in items.iter().enumerate() {
        println!("  for iter {i}: {valor}");
    }

    let mut cuenta_regresiva = 3;
    loop {
        if cuenta_regresiva == 0 {
            break;
        }
        cuenta_regresiva -= 1;
    }
    println!("loop con contador manual: {cuenta_regresiva}\n");
    iteradores::run();
}
