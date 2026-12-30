#!/bin/bash
# u14a2_igual.sh VIEJA NUEVA: sin teclas compartidas, consola e informe iguales byte a byte
D=$(mktemp -d); cd $D; export ZKA_PROJECT=$D/p.zka; n=0; m=0
printf 'El 12 de JULIO, a las 9:30,\n¿vendrá Íñigo?  «Sí» @casa €5 ÁRBOL\nab ba de ed be ex cw\n' > t.txt
$1 corpus import esp t.txt >/dev/null 2>&1; $1 corpus text dos "la casa de la ñ" >/dev/null 2>&1; $1 compose mix mez esp=0.7 dos=0.3 >/dev/null 2>&1
for f in /tmp/tecl/*.json; do
  python3 -c "
import json,sys
d=json.load(open('$f'));F=d['fingering']
for k in d['geometry']['keys']: k.pop('shared_thumb',None)
F['rest']={f:k for f,k in F['rest'].items() if F['fingers'].get(k)==f};json.dump(d,open('k.json','w'))"
  $1 keyboard show k.json >/dev/null 2>&1 || echo "NO ABRE $f"
  for t in esp compose:mez; do for l in es en; do for o in "" "--thumbs exclude" "--shift left" "--caps-lock" "--lsb 1.25" "--scope alphabetic" "--decimals 6"; do
    n=$((n+1)); for v in 1 2; do ${!v} --lang $l keyboard analyze k.json $t $o --report r.html > s$v 2>&1; mv r.html h$v 2>/dev/null; done
    cmp -s s1 s2 && cmp -s h1 h2 || { m=$((m+1)); [ $m -lt 3 ] && diff s1 s2 | head -6; }
  done; done; done
done; echo "sin compartir: $n análisis e informes, distintos $m"
