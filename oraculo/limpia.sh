#!/bin/bash
# Comprueba una rama en copia limpia: limpia.sh RAMA BASE_ZKA
set -u; export RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=/tmp/limpia-t; R=/home/claude/zka
rm -rf /tmp/limpia; mkdir /tmp/limpia; git -C $R archive $1 | tar x -C /tmp/limpia; cd /tmp/limpia
S(){ grep 'test result' | awk '{o+=$4;f+=$6}END{print o" pruebas, "f" fallos"}'; }
cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings 2>&1 | tail -1; echo "raíz: $(cargo test --locked --no-fail-fast 2>&1 | S)"
cargo build --release --locked --bin zka 2>&1 | tail -1
cmp -s $2 /tmp/limpia-t/release/zka && echo "OJO: la base y la nueva son el mismo programa"
(cd ventana/ui && npm ci --silent && echo "interfaz: $(npm test 2>&1 | grep -E '^# (pass|fail)' | tr '\n' ' ')" && npm run build 2>&1 | tail -1)
cd ventana && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings 2>&1 | tail -1; echo "ventana: $(cargo test --locked --no-fail-fast 2>&1 | S)"
python3 /home/claude/oraculo/u13b_igual.py $2 /tmp/limpia-t/release/zka $R -u14
# u13_igual.py solo sirve sin teclas compartidas desde U14-A2: usar u14a2_igual.sh
bash /home/claude/oraculo/u14a2_igual.sh $2 /tmp/limpia-t/release/zka
