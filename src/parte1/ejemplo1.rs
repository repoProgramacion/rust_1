pub fn ejemplo1(){
    println!("🚀 ¡Práctica Variables Rust - Prof. Arle! (19 Ene 2026)\n");

    // 1. VARIABLES INMUTABLES (default: seguridad como en const Java final)
    let x: i32 = 42;                    // Inferencia: i32 (default entero)
    let nombre = "Arle";                // &str (string slice, stack)
    let pi: f64 = 3.14159;              // Explícito: f64 (flotante preciso)
    let es_profesor: bool = true;       // Booleano
    let inicial: char = 'A';            // Unicode char (1 byte)

    println!("📊 Inmutables (NO mutables):");
    println!("  Entero i32: {} (tamaño: {} bytes)", x, std::mem::size_of_val(&x));
    println!("  String &str: {}", nombre);
    println!("  Flotante f64: {:.2}", pi);
    println!("  Bool: {}", es_profesor);
    println!("  Char: {}\n", inicial);

    // ❌ ERROR SI INTENTAS MUTAR: x = 50; → Rust: "cannot assign twice to immutable"

    // 2. VARIABLES MUTABLES (let mut: cambia valor, pero ownership rules)
    let mut edad = 49;                  // Inferencia u32 (edad positiva)
    println!("🔄 Antes mutación - Edad: {}", edad);

    edad += 1;                          // Mutación: suma 1 (como i++ en Java)
    println!("✅ Después mutación - Nueva edad: {}\n", edad);

    // 3. TIPOS COMPUESTOS: Tuplas y Arrays (fijos, como structs básicas)
    let persona: (String, f64, bool) = (  // Tupla: tipos mixtos
                                          String::from("Arle Morales"),     // Heap: String mutable
                                          1.75,                             // Altura f64
                                          true                              // Profesor?
    );
    println!("🏆 Tupla (accede con .0, .1):");
    println!("  Nombre: {}", persona.0);
    println!("  Altura: {:.2}m", persona.1);
    println!("  Es profe: {}\n", persona.2);

    let colores: [String; 3] = [         // Array fijo [T; N] (como Java int[3])
        String::from("Azul 🇨🇴"),
        String::from("Verde (Rust)"),
        String::from("Oro Uni")
    ];
    println!("🌈 Array [String; 3]:");
    println!("  Primer: {}", colores[0]);
    println!("  Largo: {}", colores.len());  // len() método

    // 4. SHADOWING (redeclara misma variable: nuevo scope, NO mut)
    let sombra = 10;
    println!("🌑 Shadowing antes: {}", sombra);
    let sombra = sombra * 2;             // Nueva var oculta anterior (i32 → i32)
    println!("Shadowing después: {}\n", sombra);

    // 5. CONSTANTES (compile-time, como Java public static final)
    const VELOCIDAD_LUZ: f64 = 299792458.0;
    println!("⚡ Const (inmutable eterna): {}", VELOCIDAD_LUZ);

    println!("\n🎯 ¡Fin Práctica! Rust previene bugs: inmutable > mut. Siguiente: Operadores.");
}