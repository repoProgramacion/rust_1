pub fn run() {
    println!("\n-- Operadores --");

    let a = 10;
    let b = 3;

    println!("Aritmeticos:");
    println!("  a + b = {}", a + b);
    println!("  a - b = {}", a - b);
    println!("  a * b = {}", a * b);
    println!("  a / b = {}", a / b);
    println!("  a % b = {}", a % b);

    println!("Relacionales:");
    println!("  a == b: {}", a == b);
    println!("  a != b: {}", a != b);
    println!("  a > b: {}", a > b);
    println!("  a <= b: {}", a <= b);

    let t = true;
    let f = false;
    println!("Logicos:");
    println!("  t && f: {}", t && f);
    println!("  t || f: {}", t || f);
    println!("  !t: {}", !t);

    let mut x = 1;
    x += 2;
    x *= 3;
    println!("Asignacion compuesta: {}", x);

    let bits = 0b1100u8;
    println!("Bitwise:");
    println!("  bits << 1: {:04b}", bits << 1);
    println!("  bits & 0b1010: {:04b}", bits & 0b1010);
    println!("  bits | 0b1010: {:04b}", bits | 0b1010);
    println!("  bits ^ 0b1010: {:04b}\n", bits ^ 0b1010);

    println!("Casting y precedencia:");
    let flotante = 9.9_f64;
    let entero = flotante as i32;
    println!("  as i32: {entero}");
    let prec1 = 2 + 3 * 4;
    let prec2 = (2 + 3) * 4;
    println!("  2 + 3 * 4 = {prec1}");
    println!("  (2 + 3) * 4 = {prec2}\n");
}
