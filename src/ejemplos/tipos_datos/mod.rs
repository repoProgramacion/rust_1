pub mod primitivos;
pub mod compuestos;
pub mod strings;
pub mod slices;

pub fn run() {
    println!("\n-- Tipos de datos --");
    primitivos::run();
    compuestos::run();
    strings::run();
    slices::run();
}
