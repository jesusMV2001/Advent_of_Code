use std::fs;
use std::collections::HashMap;


fn main() {
    let input = fs::read_to_string("input").expect("Error al leer el input.");

    let mut instrucciones: HashMap<&str, &str> = HashMap::new();
    
    for linea in input.lines() {
        let partes: Vec<&str> = linea.split(" -> ").collect();
        instrucciones.insert(partes[1], partes[0]);
    }

    let mut cache: HashMap<&str, u16> = HashMap::new();

    let valor = ejecutar("a", &instrucciones, &mut cache);
    println!("{valor}");
}

fn ejecutar<'a>(
    salida: &'a str, 
    instrucciones: &HashMap<&'a str, &'a str>, 
    cache: &mut HashMap<&'a str, u16>
) -> u16 {
    // Se para la recursividad hasta llegar a la instruccion que da un numero a un cable
    if let Ok(num) = salida.parse::<u16>(){
        return num;
    }
    // Se comprueba si esta en cache
    if let Some(&valor) = cache.get(salida) {
        return valor;
    }

    let operacion: &str = instrucciones.get(salida).expect("Cable no encontrado");

    let resultado: u16 = if operacion.contains("RSHIFT"){
        let partes: Vec<&str> = operacion.split(" RSHIFT ").collect();
        let valor_cable: u16 = ejecutar(partes[0], instrucciones, cache);
        let desplazamiento: u16 = partes[1].parse::<u16>().unwrap();

        valor_cable >> desplazamiento
    }else if operacion.contains("LSHIFT") {
        let partes: Vec<&str> = operacion.split(" LSHIFT ").collect();
        let valor_cable: u16 = ejecutar(partes[0], instrucciones, cache);
        let desplazamiento: u16 = partes[1].parse::<u16>().unwrap();

        valor_cable << desplazamiento
    }else if operacion.contains("OR") {
        let partes: Vec<&str> = operacion.split(" OR ").collect();
        let valor_iz: u16 = ejecutar(partes[0], instrucciones, cache);
        let valor_der: u16 = ejecutar(partes[1], instrucciones, cache);

        valor_iz | valor_der
    }else if operacion.contains("AND") {
        let partes: Vec<&str> = operacion.split(" AND ").collect();
        let valor_iz: u16 = ejecutar(partes[0], instrucciones, cache);
        let valor_der: u16 = ejecutar(partes[1], instrucciones, cache);

        valor_iz & valor_der
    }else if operacion.contains("NOT") {
        let partes: Vec<&str> = operacion.split("NOT ").collect();
        
        !ejecutar(partes[1], instrucciones, cache)
    }else {
        // para salidas tipo cable1 -> cable2
        ejecutar(operacion, instrucciones, cache)
    };

    cache.insert(salida, resultado);
    resultado
}