use std::fs;

fn main() {
    let input = fs::read_to_string("input").expect("Error al leer el input"); 
    let mut nice: usize = 0;

    let lineas: Vec<&str> = input.lines().collect();

    for linea in lineas {
        if verificar_linea(linea){
            nice += 1;
        }
    }

    println!("El numero de lineas nice es de {nice}");
}

fn verificar_linea(linea: &str) -> bool{
    let bytes = linea.as_bytes();
    let n = bytes.len();

    let mut condicion_1 = false;
    // Recorremos la línea buscando pares
    for i in 0..n - 1 {
        let par = &linea[i..i + 2];
        // Buscamos el mismo par en el resto de la cadena, 
        // pero empezando 2 posiciones más adelante para evitar el solapamiento
        if linea[i + 2..].contains(par) {
            condicion_1 = true;
            break;
        }
    }

    let condicion_2 = bytes.windows(3).any(|n| n[0]==n[2]);

    condicion_2 && condicion_1
}