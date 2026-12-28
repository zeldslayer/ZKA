# Traspaso de ZKA

Solo para la sesión principal y para quien fija valores esperados. Los ayudantes que programan no leen esta rama.

- `oraculo/`: segundas implementaciones en Python, escritas desde la norma. Sus rutas suponen que están en `/home/claude/oraculo`. `u3.py` y `u4.py` crean ahí `.in` y `.exp`; `u6.py BINARIO 40 SEMILLA`, `u7a.py BINARIO 60 SEMILLA` y `u7c.py BINARIO 150 SEMILLA` comparan con el programa. `secuencial_es.py` recorre un texto tecla a tecla con el QWERTY de España: sirve de punto de partida para el oráculo de U11. `fuzz_es.py` lo compara con el prototipo de la rama `prototipo/q51-teclado`, que espera en `/home/claude/proto`.
- `mapa/`: documentación del trabajo anterior que se podía leer: decisiones Q1–Q48, contratos, tickets e investigación. Sin código. Las aceptaciones y autorizaciones que cuenta son del código anterior y no valen para este.
