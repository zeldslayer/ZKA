# Particiones finas, huella base y pliegues por fusión

Estado: aprobado (D-095, D-104, D-105); parámetros TP-001/002/012 revisables. ADR 0025 permanece reservado para GUI.

Los textos no se retienen por defecto y la pérdida de granularidad estadística es irreversible sin reimportación. Conservar particiones finas, asignadas a partir de normalización base con esquema versionado, y fusionarlas para validación cruzada; remuestrear particiones ocupadas y no pliegues. Se descarta K=10 como valor de partida, no como opción configurable, y el hash posterior al procesamiento opcional porque cambia al variar el perfil. La elección mejora comparabilidad pero aumenta potencialmente disco/RAM, exige medición y no garantiza independencia ni anonimato; limitar exportación de huellas individuales. El número definitivo de particiones no se fija en este ADR.
