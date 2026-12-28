use comun::{Medidas, Ventana};

#[test]
fn incluyen_este_programa() {
    let medidas = Medidas::tomar(1234);
    assert_eq!(medidas.milisegundos, 1234);
    let yo = std::env::current_exe().unwrap().display().to_string();
    assert!(medidas.procesos.iter().any(|p| p.ruta == yo));
    assert!(medidas.megas > 0);
}

#[test]
fn el_texto_para_copiar_es_corto_y_sin_rutas() {
    let medidas = Medidas {
        milisegundos: 4100,
        megas: 262,
        procesos: Vec::new(),
    };
    let ventana = Ventana {
        peor_cuadro_ms: Some(33.4),
        escala: 1.5,
        ancho: 1280,
        alto: 720,
    };
    assert_eq!(
        medidas.texto("Edge 159.0", &ventana),
        "Motor: Edge 159.0\nArranque: 4100 ms\nMemoria: 262 MB\n\
         Peor cuadro (5 s): 33 ms\nEscala: 150 %\nVentana: 1280 × 720"
    );
}
