pub fn run() {
    println!("\nTipos primitivos:");

    let entero_i32: i32 = -42;
    let entero_u8: u8 = 255;
    let flotante_f32: f32 = 3.5;
    let flotante_f64 = 2.71828_f64;
    let booleano = true;
    let caracter: char = 'R';
    let byte: u8 = b'A';
    let indice: usize = 1_000_000;

    println!("  i32: {entero_i32} ({} bytes)", std::mem::size_of_val(&entero_i32));
    println!("  u8: {entero_u8} ({} bytes)", std::mem::size_of_val(&entero_u8));
    println!("  f32: {flotante_f32} ({} bytes)", std::mem::size_of_val(&flotante_f32));
    println!("  f64: {flotante_f64} ({} bytes)", std::mem::size_of_val(&flotante_f64));
    println!("  bool: {booleano} ({} bytes)", std::mem::size_of_val(&booleano));
    println!("  char: {caracter} ({} bytes)", std::mem::size_of_val(&caracter));
    println!("  byte (u8): {byte} ({} bytes)", std::mem::size_of_val(&byte));
    println!("  usize: {indice} ({} bytes)\n", std::mem::size_of_val(&indice));
}

