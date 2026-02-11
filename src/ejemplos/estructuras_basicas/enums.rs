#[derive(Debug)]
enum Estado {
    Activo,
    Inactivo,
    Pausado(u8),
}

pub fn run() {
    println!("\nEnums:");

    let estado = Estado::Pausado(15);
    let estado2 = Estado::Inactivo;
    match estado {
        Estado::Activo => println!("  estado: Activo"),
        Estado::Inactivo => println!("  estado: Inactivo"),
        Estado::Pausado(min) => println!("  estado: Pausado {min} min"),
    }

    println!("  debug: {:?}", estado2);
    let solo_debug = Estado::Activo;
    println!("  debug: {:?}\n", solo_debug);
}
