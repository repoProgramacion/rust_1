# Proyecto 1 - Rust 2026

Ejemplos basicos de Rust usando edition 2024 (vigente en 2026). El codigo esta organizado por temas y cada modulo imprime resultados al ejecutar el programa.

## Temas y carpetas

- `src/ejemplos/tipos_datos`: tipos primitivos, compuestos, strings y slices.
- `src/ejemplos/operadores`: operadores aritmeticos, relacionales, logicos, bitwise, casting y precedencia.
- `src/ejemplos/decisiones`: `if/else`, `match`, `if let`, `while let` y guards.
- `src/ejemplos/ciclos`: `loop`, `while`, `for` e iteradores (`map`, `filter`, `sum`).
- `src/ejemplos/estructuras_basicas`: arrays, `Vec`, `VecDeque`, `HashMap`, `struct`, `enum`, `Option` y `Result`.

## Version y sintaxis 2026

- Edition: `2024` (Rust estable actual para 2026).
- Formato de strings: `format!`, interpolacion con `{}`.
- Tipos genericos de la std: `Vec<T>`, `HashMap<K, V>`.
- Control de flujo: `if` como expresion, `match` exhaustivo.

## Ejecutar

```bash
cargo run
```

## Estructura rapida

```
src/
  ejemplos/
    tipos_datos/
      primitivos.rs
      compuestos.rs
      strings.rs
    operadores/
      mod.rs
    decisiones/
      mod.rs
    ciclos/
      mod.rs
    estructuras_basicas/
      mod.rs
  main.rs
```
