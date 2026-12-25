# Mezcla de corpus por proporción de grafemas

Para corpus homogéneos se permite sumar conteos; para dominios o idiomas distintos, el usuario puede asignar proporciones de texto esperado. La ponderación por grafemas evita que corpus grandes o con distinta longitud documental dominen por tamaño y preserva el significado de los costes por unidad de texto.

D-073 confirma la fórmula R(g) = Σᵢ wᵢ Cᵢ(g)/Nᵢ, donde los pesos normalizados representan proporciones de grafemas. La frecuencia relativa se deriva dividiendo R(g) entre Σᵢ wᵢ Tᵢ/Nᵢ para las ventanas de su familia, siempre que el denominador sea positivo. Con pesos proporcionales al tamaño se obtiene la suma directa. La equivalencia entre mezcla de tasas y promedio de costes se limita a componentes aditivos normalizados por grafema; los componentes no lineales requieren una política explícita.
