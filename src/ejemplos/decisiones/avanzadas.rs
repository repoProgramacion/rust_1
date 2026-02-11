pub fn run() {
    println!("\nDecision avanzada:");

    let valor = Some(7);
    if let Some(n) = valor {
        println!("  if let Some: {n}");
    }

    let mut pila = vec![1, 2, 3];
    while let Some(tope) = pila.pop() {
        println!("  while let pop: {tope}");
        if tope == 2 {
            break;
        }
    }

    let punto = (3, 4);
    let descripcion = match punto {
        (0, 0) => "origen",
        (x, 0) | (0, x) => {
            let _ = x;
            "sobre un eje"
        }
        (x, y) if x == y => "diagonal",
        _ => "otro",
    };
    println!("  match guard: {descripcion}\n");
}

