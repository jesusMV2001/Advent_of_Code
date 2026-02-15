use std::fs;

fn main() {
    let dim_y = 1000;
    let mut matriz: Vec<usize> = vec![0; dim_y*dim_y];

    let input= fs::read_to_string("input").expect("Error al leer el input.");

    let lineas: Vec<&str> = input.lines().collect();

    for linea in lineas {
        let s: Vec<&str> = linea.split_whitespace().collect();
    
        let obtener_coordinadas = |c: &str| -> (usize, usize) {
            let mut partes = c.split(',').map(|n| n.parse().unwrap());
            (partes.next().unwrap(), partes.next().unwrap())
        };

        if s[0] == "toggle" {
            let (x1, y1) = obtener_coordinadas(s[1]);
            let (x2, y2) = obtener_coordinadas(s[3]);

            toggle(&mut matriz, x1, y1, x2, y2, dim_y);
        }else{
            let (x1, y1) = obtener_coordinadas(s[2]);
            let (x2, y2) = obtener_coordinadas(s[4]);

            if s[1] == "on" {
                turn_on(&mut matriz, x1, y1, x2, y2, dim_y);
            }else {
                turn_off(&mut matriz, x1, y1, x2, y2, dim_y);
            }
        }
    }

    let brillo_total: usize = matriz.iter().sum();
    println!("El brillo total es de {brillo_total}");
}

fn toggle(matriz: &mut [usize], x1: usize, y1: usize, x2: usize, y2:usize, dim_y: usize) {
    for i in x1..=x2 {
        for j in y1..=y2 {
            matriz[i*dim_y + j] += 2; 
        }
    } 
}

fn turn_on(matriz: &mut [usize], x1: usize, y1: usize, x2: usize, y2:usize, dim_y: usize) {
    for i in x1..=x2 {
        for j in y1..=y2 {
            matriz[i*dim_y + j] += 1; 
        }
    } 
}

fn turn_off(matriz: &mut [usize], x1: usize, y1: usize, x2: usize, y2:usize, dim_y: usize) {
    for i in x1..=x2 {
        for j in y1..=y2 {
            if matriz[i*dim_y + j] > 0 {
                matriz[i*dim_y + j] -= 1; 
            }
        }
    } 
}