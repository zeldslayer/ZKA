# Persistencia híbrida y versiones inmutables

Se elige SQLite para organización y transacciones y formatos abiertos versionados para intercambio; los perfiles estadísticos grandes podrán tener representaciones compactas si las mediciones lo justifican. Los recursos de ejecuciones guardadas se fijan en versiones inmutables para evitar que cambios posteriores alteren su reproducibilidad.
