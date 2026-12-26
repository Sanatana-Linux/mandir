#!/usr/bin/env bash
# Tests for scripts/build-groups.sh. Works on a copy of install.sh in a temp
# dir; touches nothing in the real checkout.
#   ./scripts/test-build-groups.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail=0
check() { # name expected actual
	if [ "$2" = "$3" ]; then echo "ok   $1"; else
		echo "FAIL $1 (expected '$2', got '$3')"
		fail=1
	fi
}
fresh() { cp "$root/install.sh" "$tmp/"; }
run() {
	set +e
	"$here/build-groups.sh" "$@" >/dev/null 2>&1
	echo $?
	set -e
}

fresh
check "the checked-in install.sh matches" 0 "$(run --check "$tmp")"

fresh
sed -i 's/ -p mcal$//' "$tmp/install.sh"
check "the missing-crate fixture actually changes install.sh" 1 \
	"$(
		cmp -s "$root/install.sh" "$tmp/install.sh"
		echo $?
	)"
check "a crate missing from an install.sh group fails" 1 "$(run --check "$tmp")"

fresh
sed -i 's/ -p mpicker//; s/ -p mcal$/ -p mcal -p mpicker/' "$tmp/install.sh"
check "a crate moved to another install.sh group fails" 1 "$(run --check "$tmp")"

while IFS= read -r group; do
	check "CI references an existing build group ($group)" 0 "$(run crates "$group")"
done < <(sed -n 's|.*\./scripts/build-groups.sh run \([^ ]*\).*|\1|p' "$root/.github/workflows/ci.yml")

check "an unknown group fails" 1 "$(run run nope true)"
check "run without a command is a usage error" 2 "$(run run shell)"
check "each without a command is a usage error" 2 "$(run each)"
check "the names" "compositor shell" "$("$here/build-groups.sh" names | paste -sd' ')"
# printf prints each argument on its own line: one word per argument proves
# the crate list reaches the command already split. Expected is derived from
# the group itself so adding a crate to it does not stale this test.
want="x"
for c in $("$here/build-groups.sh" crates shell); do want="$want|-p|$c"; done
check "run passes -p <crate> as separate arguments" "$want" \
	"$("$here/build-groups.sh" run shell printf '%s\n' x 2>/dev/null | paste -sd'|')"
check "each runs every group" "$("$here/build-groups.sh" names | wc -l | tr -d ' ')" \
	"$("$here/build-groups.sh" each true 2>&1 | grep -c '^build-groups: \[')"
check "each stops at the first failing group" 1 "$("$here/build-groups.sh" each false 2>&1 | grep -c '^build-groups: \[')"

exit "$fail"
