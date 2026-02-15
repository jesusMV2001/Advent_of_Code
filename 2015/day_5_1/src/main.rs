use std::fs;

fn main() {
    let mut nice = 0;
    let input = fs::read_to_string("input").expect("Error al leer el input");

    let lineas: Vec<&str> = input.lines().collect();

    for linea in lineas {
        if linea.contains("ab") || linea.contains("cd") || linea.contains("pq") || linea.contains("xy") {
            continue;
        }
        if validar_linea_funcional(linea) {
            nice += 1;
        }
    }

    println!("Hay un total de {nice} string nice");
}

fn validar_linea_funcional(linea: &str) -> bool {
    let vocales: usize = linea.chars()
        .filter(|c| "aeiou".contains(*c))
        .count();

    let doble_letra: bool = linea.as_bytes()
        .windows(2)
        .any(|par| par[0] == par[1]);

    vocales >= 3 && doble_letra
}

fn _validar_linea(linea: &str) -> bool {
    let mut vocales: i32 = 0;
    let mut doble_letra: bool = false;
    let mut index: i32 =0;
    let mut anterior:u8 = 0;

    for i in linea.bytes() {
        match i {
            b'a' => vocales += 1,
            b'e' => vocales += 1,
            b'i' => vocales += 1,
            b'o' => vocales += 1,
            b'u' => vocales += 1,
            _ => (),
        }

        if index == 0 {
            index += 1;
        }else if !doble_letra && anterior.eq(&i) {
            doble_letra = true;
        }
        anterior = i;
    }

    vocales >= 3 && doble_letra
}