#!/usr/bin/env bash
# Breaks thirteen rules in a throwaway copy. The tests must notice every one.
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
SRC=$(cd "$(dirname "$0")/../contracts/freeze" && pwd)
D=$(mktemp -d); cp -r "$SRC"/{Cargo.toml,Cargo.lock,src} "$D"/; cd "$D" || exit 1

break_rule() { # file, rule, replacement
  python3 - "src/$1" "$2" "$3" <<'PY' || exit 1
import sys
path, rule, new = sys.argv[1:]
text = open(path).read()
if rule not in text:
    sys.exit("rule not found: " + rule)
open(path, "w").write(text.replace(rule, new, 1))
PY
}
break_rule lib.rs 'if officer == case.opened_by {' 'if false {'
break_rule cases.rs 'if left == 0 {' 'if true {'
break_rule lib.rs '&& StellarAssetClient::new(e, &config.token).authorized(&holder)' '&& false'
break_rule cases.rs 'who.require_auth();' ''
break_rule lib.rs 'panic_with_error!(e, Error::TooSoon);' ''
break_rule lib.rs 'if !upheld && !case.court {' 'if !upheld {'
break_rule lib.rs $'let case = cases::get_open(e, case_id);\n        if case.order.is_some() {' $'let case = cases::get_open(e, case_id);\n        if false {'
break_rule lib.rs 'panic_with_error!(e, Error::NoOrder);' ''
break_rule lib.rs 'panic_with_error!(e, Error::NoticeRunning);' ''
break_rule lib.rs 'panic_with_error!(e, Error::AppealPending);' ''
break_rule lib.rs 'case.holder.require_auth();' ''
break_rule lib.rs 'cases::config(e).reviewer.require_auth();' ''
break_rule cases.rs $'set(&Key::Case(case_id), case);\n    renew(e, &Key::Case(case_id));' 'set(&Key::Case(case_id), case);'

cargo test -j3 2>&1 | grep -E "^error|FAILED|test result"
