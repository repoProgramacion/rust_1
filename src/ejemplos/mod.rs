pub mod tipos_datos;
pub mod operadores;
pub mod decisiones;
pub mod ciclos;
pub mod estructuras_basicas;

pub fn run_all() {
    println!("\n=== Ejemplos Rust 2026 ===");
    tipos_datos::run();
    operadores::run();
    decisiones::run();
    ciclos::run();
    estructuras_basicas::run();
}
