use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("Error al leer el input");
    
    let mut suma = 0;

    for linea in input.lines() {
        let cont_linea = linea.len();
        let cont_mem = contar_memoria(linea);

        suma += cont_linea - cont_mem;
    }

    println!("{suma}");
}

fn contar_memoria(linea: &str) -> usize {
    let mut cuenta = 0;

    // Quitamos las comillas del principio y del final (el problema garantiza que están)
    let s = &linea[1..linea.len()-1];
    let mut chars = s.chars();

    while let Some(c) = chars.next() {
        if c == '\\' {
            // Si encontramos un \, miramos el siguiente para saber qué es
            match chars.next() {
                Some('\\') | Some('\"') => {
                    cuenta += 1; // Saltamos el segundo carácter y contamos 1
                }
                Some('x') => {
                    // Saltamos los dos caracteres del hexadecimal (ej: 27)
                    chars.next();
                    chars.next();
                    cuenta += 1;
                }
                _ => {}
            }
        } else {
            cuenta += 1; // Carácter normal
        }
    }
    cuenta
}