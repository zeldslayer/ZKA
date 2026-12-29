# Teclados de Linux ya resueltos (include incluidos), uno por archivo.
for l in latam gb fr de it pt "br abnt2" "us intl" "us dvorak" "es dvorak" "latam dvorak" "us colemak" "latam colemak" "us norman" es us; do
  set -- $l; n=$1${2:+-$2}
  printf 'xkb_keymap {\n xkb_keycodes { include "evdev+aliases(qwerty)" };\n xkb_types { include "complete" };\n xkb_compat { include "complete" };\n xkb_symbols { include "pc+%s%s+inet(evdev)" };\n xkb_geometry { include "pc(pc105)" };\n};\n' "$1" "${2:+($2)}" | xkbcomp -w 0 -xkb - "$(dirname $0)/$n.xkb" 2>&1 | grep -i error
  echo "$n $(grep -c 'key *<' $(dirname $0)/$n.xkb)"
done
