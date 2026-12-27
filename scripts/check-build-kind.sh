#!/bin/sh
# check-build-kind.sh KIND BINARY: fails unless BINARY, an app with CatTyping+, was compiled as KIND (release or test).
# plus/app/license.rs puts the kind into the binary, so this reads what was built, not what a file is called.
set -eu
[ $# -eq 2 ] || { sed -n '2,3p' "$0" >&2; exit 2; }
found=$(LC_ALL=C grep -a -o 'cattyping-build=[a-z]*;' "$2" | sort -u | tr '\n' ' ')
[ "$found" = "cattyping-build=$1; " ] || { echo "$2 is not a $1 build (found: ${found:-no mark})" >&2; exit 1; }
