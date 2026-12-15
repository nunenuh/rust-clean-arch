#!/usr/bin/env bash
# Make a Standard-tier module from templates/module/ and wire it in.
#
#   scripts/new-module.sh <name> [plural]      e.g.  note   |  line_item line_items
#
# <name> is singular snake_case (module folder, types); [plural] names the table (default <name>s).
# The module starts as a user-owned CRUD resource with a title and description; change it to fit.
set -euo pipefail

cd "$(dirname "$0")/.."

die() { echo "new-module: $*" >&2; exit 1; }

name=${1:-}
plural=${2:-${name}s}
snake='^[a-z][a-z0-9]*(_[a-z0-9]+)*$'
[[ $name =~ $snake ]] || die "usage: scripts/new-module.sh <name> [plural]  (singular snake_case, e.g. note or line_item)"
[[ $plural =~ $snake ]] || die "plural must be snake_case: $plural"
[[ $name != "$plural" ]] || die "name and plural must differ"
# Rust keywords, our own names, and every dependency crate (a module named `uuid` would shadow the crate).
deps=$(sed -nE 's/^([A-Za-z0-9_-]+) *=.*/\1/p' Cargo.toml migration/Cargo.toml | tr '-' '_' | tr '\n' ' ')
reserved=" as async await box break const crate dyn else enum fn for if impl in let loop match mod move mut pub ref
    return self static struct super trait type use where while abstract become do final gen macro override priv try
    typeof unsized virtual yield std core alloc app migration common tests $deps "
reserved=" $(tr -s ' \n' '  ' <<<"$reserved") "
for word in "$name" "$plural"; do
    [[ $reserved != *" $word "* ]] || die "'$word' is a Rust keyword or a crate name; pick another"
done
[[ ! -e src/modules/$name ]] || die "src/modules/$name already exists"
[[ ! -e src/dbase/psql/models/$name.rs ]] || die "src/dbase/psql/models/$name.rs already exists"
[[ ! -e tests/${name}_api_test.rs ]] || die "tests/${name}_api_test.rs already exists"
grep -q "new-module: mod" src/modules/mod.rs || die "marker comments are missing (see specs/guides/tooling.md)"

pascal() { sed -E 's/(^|_)([a-z0-9])/\U\2/g' <<<"$1"; }
Name=$(pascal "$name")
Names=$(pascal "$plural")
NAME=${name^^}
url=${plural//_/-}

last=$(ls migration/src/psql | sed -nE 's/^m[0-9]{8}_([0-9]{6})_.*\.rs$/\1/p' | sort | tail -1)
migration=m$(date -u +%Y%m%d)_$(printf '%06d' $((10#${last:-0} + 1)))_create_${plural}

render() { # <template> <target>
    mkdir -p "$(dirname "$2")"
    sed -e "s/__names__/$plural/g; s/__Names__/$Names/g; s/__name__/$name/g; s/__Name__/$Name/g" \
        -e "s/__NAME__/$NAME/g; s/__url__/$url/g" "$1" >"$2"
}

# 1. files
T=templates/module
while IFS= read -r -d '' tmpl; do
    rel=${tmpl#"$T"/}
    rel=${rel%.tmpl}
    rel=${rel//create___names__/$migration}
    rel=${rel//__name__/$name}
    render "$tmpl" "$rel"
    echo "  created $rel"
done < <(find "$T" -name '*.tmpl' -print0 | sort -z)

# 2. wiring: put a line above a marker comment, with the marker's indentation
insert() { # <file> <marker> <line>
    grep -q "// new-module: $2\$" "$1" || grep -q "// new-module: $2 " "$1" || die "marker '$2' missing in $1"
    awk -v m="// new-module: $2" -v l="$3" '
        { t = $0; sub(/^[ \t]+/, "", t) }
        t == m || index(t, m " ") == 1 { match($0, /^[ \t]*/); print substr($0, 1, RLENGTH) l }
        { print }' "$1" >"$1.tmp" && mv "$1.tmp" "$1"
    echo "  wired   $1"
}
# add <name> to `use crate::modules::{...};` (one line or wrapped by rustfmt), kept sorted
use_module() {
    NAME_TO_ADD=$name perl -0777 -pi -e '
        s#^use crate::modules::\{([^\}]*)\};#
            my @m = grep { length } split /[\s,]+/, $1;
            "use crate::modules::{" . join(", ", sort(@m, $ENV{NAME_TO_ADD})) . "};"
        #me or die "no `use crate::modules::{...};` in $ARGV\n";
    ' "$1"
}

insert src/modules/mod.rs mod "pub mod $name; // Standard"
insert src/startup.rs state "pub $name: $name::${Name}State,"
insert src/startup.rs build "$name: $name::build(deps),"
insert src/http/router.rs route ".nest(\"/api/v1/$url\", $name::apiv1::router())"
insert src/http/openapi.rs openapi "doc.merge($name::apiv1::ApiDoc::openapi());"
insert src/dbase/psql/models/mod.rs model "pub mod $name;"
insert migration/src/psql/mod.rs migration-mod "mod $migration;"
insert migration/src/psql/mod.rs migration-list "Box::new($migration::Migration),"
for f in src/startup.rs src/http/router.rs src/http/openapi.rs; do use_module "$f"; done

if command -v cargo >/dev/null; then cargo fmt --all; fi

cat <<MSG

Module '$name' is ready: /api/v1/$url, table '$plural'.
Next:
  1. make test-db            # the generated tests pass as they are
  2. change the entity in src/modules/$name/domain.rs and follow the compiler
  3. read specs/guides/adding-a-module.md
MSG
