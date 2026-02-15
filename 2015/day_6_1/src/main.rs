use std::fs;

fn main() {
    let mut matriz = [[false; 1000]; 1000];    

    let input = fs::read_to_string("input").expect("Error al leer el input.");

    let lineas: Vec<&str> = input.lines().collect();

    for linea in lineas {
        let s: Vec<&str> = linea.split_whitespace().collect();

        //str to (usize, usize)
        let parse_cord = |c: &str| -> (usize, usize) {
            let mut partes = c.split(',').map(|n| n.parse().unwrap());
            (partes.next().unwrap(), partes.next().unwrap())
        };

        if s[0] == "toggle"{
            let (x1, y1) = parse_cord(s[1]);
            let (x2, y2) = parse_cord(s[3]);

            toggle_grid(&mut matriz, x1, y1, x2, y2);
        }else{
            let (x1, y1) = parse_cord(s[2]);
            let (x2, y2) = parse_cord(s[4]);

            if s[1] == "on"{
                turn_on_grid(&mut matriz, x1, y1, x2, y2);
            }else {
                turn_off_grid(&mut matriz, x1, y1, x2, y2);
            }
            
        }
    }

    let mut n = 0;
    for i in 0..1000 {
        for j in 0..1000 {
            if matriz[i][j]{
                n += 1;
            }
        }
    }

    println!("{n}");
}

fn toggle_grid(matriz: &mut [[bool; 1000]; 1000], x1: usize, y1: usize, x2: usize, y2: usize) {
    for i in x1..=x2 {
        for j in y1..=y2{
            matriz[i][j] = !matriz[i][j];
        }
    }
}

fn turn_off_grid(matriz: &mut [[bool; 1000]; 1000], x1: usize, y1: usize, x2: usize, y2: usize) {
    for i in x1..=x2 {
        for j in y1..=y2{
            matriz[i][j] = false;
        }
    }
}

fn turn_on_grid(matriz: &mut [[bool; 1000]; 1000], x1: usize, y1: usize, x2: usize, y2: usize) {
    for i in x1..=x2 {
        for j in y1..=y2{
            matriz[i][j] = true;
        }
    }
}