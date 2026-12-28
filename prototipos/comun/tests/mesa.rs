use comun::{Capa, Mesa, Nivel, Teclado};

fn texto(mesa: &Mesa, id: &str) -> Option<String> {
    let vista = mesa.vista(0.0);
    let tecla = vista.teclas.into_iter().find(|t| t.id == id);
    tecla.expect("la tecla existe").texto
}

// Las letras salen de la distribución española: a en C01, s en C02.
#[test]
fn intercambiar_cambia_lo_que_escriben_las_dos_teclas() {
    let mut mesa = Mesa::nueva();
    assert_eq!(texto(&mesa, "C01").as_deref(), Some("a"));
    mesa.intercambiar("C01", "C02").unwrap();
    assert_eq!(texto(&mesa, "C01").as_deref(), Some("s"));
    assert_eq!(texto(&mesa, "C02").as_deref(), Some("a"));
}

#[test]
fn deshacer_y_rehacer_dejan_todo_identico() {
    let mut mesa = Mesa::nueva();
    let antes = mesa.vista(0.0);
    assert!(!mesa.deshacer());
    mesa.intercambiar("C01", "C02").unwrap();
    let cambiada = mesa.vista(0.0);
    assert!(mesa.deshacer());
    assert_eq!(mesa.vista(0.0).teclas, antes.teclas);
    assert!(mesa.rehacer());
    assert_eq!(mesa.vista(0.0).teclas, cambiada.teclas);
}

#[test]
fn reiniciar_vuelve_al_principio_y_se_puede_deshacer() {
    let mut mesa = Mesa::nueva();
    let antes = mesa.vista(0.0);
    mesa.intercambiar("C01", "C02").unwrap();
    mesa.intercambiar("D01", "D02").unwrap();
    let cambiada = mesa.vista(0.0);
    mesa.reiniciar();
    assert_eq!(mesa.vista(0.0).teclas, antes.teclas);
    assert!(mesa.deshacer());
    assert_eq!(mesa.vista(0.0).teclas, cambiada.teclas);
}

// Capa de demostración: 7 8 9 en D07..D09. Se activa con A06 (ISO) y LT2 (ErgoDox).
#[test]
fn teclado_capa_y_nivel_cambian_lo_que_se_ve() {
    let mut mesa = Mesa::nueva();
    mesa.elegir_nivel(Nivel::Shift);
    assert_eq!(texto(&mesa, "C01").as_deref(), Some("A"));
    mesa.elegir_nivel(Nivel::AltGr);
    assert_eq!(texto(&mesa, "E02").as_deref(), Some("@"));
    mesa.elegir_nivel(Nivel::Normal);
    for (teclado, activa) in [(Teclado::Iso, "A06"), (Teclado::Ergodox, "LT2")] {
        mesa.elegir_teclado(teclado);
        mesa.elegir_capa(Capa::Numeros);
        assert_eq!(texto(&mesa, "D07").as_deref(), Some("7"));
        assert_eq!(texto(&mesa, activa).as_deref(), Some("Números"));
        mesa.elegir_capa(Capa::Base);
        assert_eq!(texto(&mesa, "C01").as_deref(), Some("a"));
    }
}

#[test]
fn intercambiar_en_una_capa_no_toca_la_base() {
    let mut mesa = Mesa::nueva();
    mesa.elegir_capa(Capa::Numeros);
    mesa.intercambiar("D07", "D08").unwrap();
    assert_eq!(texto(&mesa, "D07").as_deref(), Some("8"));
    mesa.elegir_capa(Capa::Base);
    assert_eq!(texto(&mesa, "D07").as_deref(), Some("u"));
}

// Sin cifras esperadas: solo relaciones entre lo que la propia mesa da. Las
// cifras las compara quien revisa con `zka` (examples/cifras.rs).
#[test]
fn los_resultados_cambian_con_las_teclas_y_vuelven_al_deshacer() {
    let mut mesa = Mesa::nueva();
    let antes = mesa.resultados().clone();
    let sfb = antes.sfb.as_ref().expect("hay texto");
    assert_eq!(sfb.diferencia, Some(0.0));
    assert!(antes.alternancia.is_some() && antes.cobertura.is_some());
    assert_eq!(antes.dedos.len(), 10);

    mesa.intercambiar("C01", "D03").unwrap();
    let despues = mesa.resultados().clone();
    let cambiado = despues.sfb.as_ref().expect("hay texto");
    assert_ne!(cambiado.parte, sfb.parte);
    assert_eq!(cambiado.diferencia, Some(cambiado.valor - sfb.valor));

    mesa.deshacer();
    assert_eq!(mesa.resultados().cifras(), antes.cifras());
}

#[test]
fn un_intercambio_imposible_no_cambia_nada() {
    let mut mesa = Mesa::nueva();
    assert!(mesa.intercambiar("C01", "NADA").is_err());
    mesa.elegir_capa(Capa::Numeros);
    // B99 es Mayús: su tecla no admite nada más.
    assert!(mesa.intercambiar("B99", "D07").is_err());
    assert!(!mesa.vista(0.0).puede_deshacer);
}
