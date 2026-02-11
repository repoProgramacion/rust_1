pub fn run() {
    println!("\nStrings: &str y String");

    let saludo: &str = "Hola";
    let mut nombre = String::from("Rust");
    nombre.push('!');

    let combinado = format!("{saludo}, {nombre}");
    println!("  &str: {saludo}");
    println!("  String: {nombre}");
    println!("  format!: {combinado}");

    let slice = &nombre[0..4];
    println!("  slice: {slice}\n");
}

