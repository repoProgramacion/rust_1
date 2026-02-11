pub fn run() {
    println!("\nIteradores:");

    let datos = vec![1, 2, 3, 4];
    let cuadrados: Vec<i32> = datos.iter().map(|n| n * n).collect();
    println!("  map -> {:?}", cuadrados);

    let pares: Vec<i32> = datos.into_iter().filter(|n| n % 2 == 0).collect();
    println!("  filter -> {:?}", pares);

    let suma: i32 = (1..=5).sum();
    println!("  sum 1..=5 -> {suma}\n");
}

