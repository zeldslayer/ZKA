use comun::{Columna, Fila, Tabla};

#[test]
fn tiene_cien_mil_filas_siempre_iguales() {
    let (una, otra) = (Tabla::nueva(), Tabla::nueva());
    let todas = una.consultar("", Columna::Patron, false);
    assert_eq!(todas.len(), 100_000);
    assert_eq!(una.filas(&todas[..50]), otra.filas(&todas[..50]));
    assert_eq!(todas, otra.consultar("", Columna::Patron, false));
}

/// El orden del alfabeto español, con la ñ entre la n y la o.
fn alfabetico(patron: &str) -> Vec<usize> {
    let alfabeto: Vec<char> = "abcdefghijklmnñopqrstuvwxyz".chars().collect();
    let lugar = |c| alfabeto.iter().position(|&a| a == c).unwrap();
    patron.chars().map(lugar).collect()
}

fn ordenada<T: PartialOrd>(filas: &[&Fila], descendente: bool, clave: impl Fn(&Fila) -> T) -> bool {
    filas.windows(2).all(|par| {
        let (a, b) = (clave(par[0]), clave(par[1]));
        if descendente {
            a >= b
        } else {
            a <= b
        }
    })
}

#[test]
fn ordena_por_cualquier_columna_en_los_dos_sentidos() {
    let tabla = Tabla::nueva();
    for descendente in [false, true] {
        let pedir = |columna| tabla.filas(&tabla.consultar("", columna, descendente));
        let por_patron = pedir(Columna::Patron);
        assert!(ordenada(&por_patron, descendente, |f| alfabetico(
            &f.patron
        )));
        let por_apariciones = pedir(Columna::Apariciones);
        assert!(ordenada(&por_apariciones, descendente, |f| f.apariciones));
        let por_parte = pedir(Columna::Porcentaje);
        assert!(ordenada(&por_parte, descendente, |f| f.porcentaje));
        let por_dedos = pedir(Columna::Dedos);
        assert!(ordenada(&por_dedos, descendente, |f| f.dedos.clone()));
        assert_eq!(por_dedos.len(), 100_000);
    }
}

#[test]
fn filtra_por_texto_del_patron() {
    let tabla = Tabla::nueva();
    let todas = tabla.consultar("", Columna::Apariciones, true);
    let halladas = tabla.consultar(" Ña ", Columna::Apariciones, true);
    let contienen = |f: &&Fila| f.patron.contains("ña");
    assert!(!halladas.is_empty());
    assert!(tabla.filas(&halladas).iter().all(contienen));
    let cuantas = tabla.filas(&todas).into_iter().filter(contienen).count();
    assert_eq!(halladas.len(), cuantas);
    assert!(tabla.consultar("123", Columna::Patron, false).is_empty());
}
