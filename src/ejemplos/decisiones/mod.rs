pub mod avanzadas;

pub fn run() {
    println!("\n-- Estructuras de decision --");

    let nota = 78;

    if nota >= 90 {
        println!("if/else: A");
    } else if nota >= 80 {
        println!("if/else: B");
    } else if nota >= 70 {
        println!("if/else: C");
    } else {
        println!("if/else: D");
    }

    let es_aprobado = if nota >= 70 { true } else { false };
    println!("if como expresion: {}", es_aprobado);

    let dia = 3;
    let nombre = match dia {
        1 => "Lunes",
        2 => "Martes",
        3 => "Miercoles",
        4 => "Jueves",
        5 => "Viernes",
        _ => "Fin de semana",
    };
    println!("match: {nombre}\n");
    avanzadas::run();
}
