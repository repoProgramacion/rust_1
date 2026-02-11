pub fn run() {
    println!("\nTipos compuestos:");

    let tupla: (i32, f64, bool) = (-7, 1.5, true);
    let (a, b, c) = tupla;
    println!("  tupla.0: {}, .1: {}, .2: {}", tupla.0, tupla.1, tupla.2);
    println!("  destructuring: a={a}, b={b}, c={c}");

    let mut arreglo: [i32; 4] = [10, 20, 30, 40];
    arreglo[2] = 99;
    println!("  array len: {}", arreglo.len());
    println!("  array[2]: {}", arreglo[2]);

    let matriz: [[i32; 2]; 2] = [[1, 2], [3, 4]];
    println!("  matriz[1][0]: {}\n", matriz[1][0]);
}

