# Encargo U5-E: correcciones de la revisión de U5

Cada punto: prueba en rojo, corrección, un commit.

1. **Daño oculto por una incompatibilidad.** Al cargar un compuesto se comprueban antes que ningún corpus: que haya componentes, que los pesos estén o falten según el modo, que sean finitos y no negativos, que alguno sea positivo, y nombre y número de versión de cada corpus referido (`check_number`, `valid_name`). Todo ello es `Corrupt` también si otro corpus es `Incompatible`, en `load_composite`, `verify` y `back_up`; lo del nombre y el número, también en `list_composites`. Que `different_rules` sea falso no se puede saber sin leer las reglas de un corpus incompatible: se declara como límite.
2. **Coste de `sum`.** Lineal en miembros × familias. Aceptación: 1.000 corpus de un documento con 200 familias en menos de 0,5 s en release; se mide y se anota, sin prueba de tiempo.
3. **Umbrales alcanzados.** `SmallSampleHighWeight` y `HighConcentration` advierten si el valor es ≥ umbral × (1 − 1e-12): el redondeo no oculta un valor que alcanza el umbral. Casos: pesos 20/70/10, 20/76/4 y 0,2/0,12/0,68 advierten con 0,20; 19,9/80,1 no.
4. **Pesos ínfimos.** El mínimo normalizado pasa de `f64::MIN_POSITIVE` a 1e-200; por debajo, `InvalidWeight`. Así ningún término llega a ser subnormal, sea cual sea N. Casos: 1 y 1e-201 → `InvalidWeight`; 1 y 1e-199 → válido, y si solo el segundo tiene la familia, fracción C/T con error ≤ 1e-14, también con N cercano a 2⁶⁴ (prueba interna).
5. **`uncertainty`.** El solapamiento se busca con una sola pasada sobre las huellas de todos, no por parejas.
6. **`docs/U5.md`:** un nombre en NFD vuelve en NFC al cargar; `Overlap` es cuadrático en corpus; un documento sin grafemas en común también cuenta como solapamiento; ventanas por grafema puede dar 1 + 2⁻⁵²; `verify` recarga cada corpus por compuesto.
