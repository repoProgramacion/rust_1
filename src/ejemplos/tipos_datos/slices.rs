pub fn run() {
    println!("\nSlices:");

    let datos = [10, 20, 30, 40, 50];
    let subarreglo = &datos[1..4];
    println!("  datos: {:?}", datos);
    println!("  slice [1..4]: {:?}", subarreglo);

    let texto = String::from("Rust2026");
    let prefijo = &texto[0..4];
    let sufijo = &texto[4..];
    println!("  texto: {texto}");
    println!("  prefijo: {prefijo}, sufijo: {sufijo}\n");
}

