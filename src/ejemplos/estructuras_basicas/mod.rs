use std::collections::{HashMap, VecDeque};

mod enums;

#[derive(Debug)]
struct Persona {
    nombre: String,
    edad: u8,
}

pub fn run() {
    println!("\n-- Arrays y estructuras basicas --");

    let arreglo: [i32; 3] = [1, 2, 3];
    println!("array: {:?}", arreglo);

    let mut vector = vec![10, 20, 30];
    vector.push(40);
    println!("vector: {:?}", vector);

    let mut cola: VecDeque<&str> = VecDeque::new();
    cola.push_back("A");
    cola.push_back("B");
    println!("VecDeque front: {:?}", cola.front());

    let persona = Persona {
        nombre: String::from("Arle"),
        edad: 49,
    };
    println!("struct nombre: {}, edad: {}", persona.nombre, persona.edad);

    let mut mapa: HashMap<&str, i32> = HashMap::new();
    mapa.insert("uno", 1);
    mapa.insert("dos", 2);
    println!("HashMap: {:?}", mapa);

    let resultado: Result<i32, &str> = Ok(5);
    let opcion: Option<i32> = Some(10);
    println!("Result: {:?}, Option: {:?}\n", resultado, opcion);
    enums::run();
}
