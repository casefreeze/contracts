#!/usr/bin/env bash
# Breaks one rule at a time in a throwaway copy. The tests must notice every one.
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
SRC=$(cd "$(dirname "$0")/../contracts/freeze" && pwd)
D=$(mktemp -d); mkdir "$D/freeze"; cp -r "$SRC"/{Cargo.toml,Cargo.lock,src} "$D/freeze/"
cp -r "$SRC"/../{test-holder,test-wallet} "$D/"; cd "$D/freeze" || exit 1 # the tests use the two contracts next door
# The broken copy builds in the same target folder as the real code, and cargo would think that build
# newer than the sources. Remove it on the way out, or the next test run uses the broken code.
trap 'cargo clean -q -p casefreeze; rm -rf "$D"' EXIT
cp -r src src.good
missed=0

check() { # what the rule protects, file, rule, replacement
  rm -rf src; cp -r src.good src
  python3 - "src/$2" "$3" "$4" <<'PY' || exit 1
import sys
path, rule, new = sys.argv[1:]
text = open(path).read()
if rule not in text:
    sys.exit("rule not found: " + rule)
open(path, "w").write(text.replace(rule, new, 1))
PY
  if cargo test -j3 --locked >out.log 2>&1; then
    echo "NOT NOTICED    $1"; missed=1
  elif grep -q "test result: FAILED" out.log; then
    echo "noticed        $1"
  else
    echo "DID NOT BUILD  $1"; missed=1
  fi
}

check "a different officer must confirm" lib.rs 'if officer == case.opened_by {' 'if false {'
check "another open case keeps the freeze" cases.rs 'let last = standing.open == 0;' 'let last = true;'
check "going around the contract shows" lib.rs 'matches!(token.try_authorized(&holder), Ok(Ok(true)))' 'false'
check "officers must sign" cases.rs 'who.require_auth();' ''
check "one officer cannot repeat a freeze" lib.rs 'panic_with_error!(e, Error::TooSoon);' ''
check "the reviewer cannot release a court order" lib.rs 'if !upheld && !case.court {' 'if !upheld {'
check "one officer cannot withdraw an ordered freeze" lib.rs $'let case = cases::get_open(e, case_id);\n        if case.order.is_some() {' $'let case = cases::get_open(e, case_id);\n        if false {'
check "only the holder can appeal" lib.rs 'case.holder.require_auth();' ''
check "only the reviewer can decide" lib.rs 'cases::config(e).reviewer.require_auth();' ''
check "renewing early costs nothing" cases.rs 'const RENEW_BELOW: u32 = 60 * DAY;' 'const RENEW_BELOW: u32 = 90 * DAY;'
check "a change keeps the case stored" cases.rs $'set(&Key::Case(case_id), case);\n    renew(e, &Key::Case(case_id));' 'set(&Key::Case(case_id), case);'
check "the reviewer must sign a hand-back" lib.rs 'config.reviewer.require_auth();' ''
check "a setup is checked" lib.rs 'cases::check_people(e, &officers, &reviewer);' ''
check "no hand-back while a case is open" lib.rs 'panic_with_error!(e, Error::CasesOpen);' ''
check "a lapsed case is not applied again" lib.rs 'if cases::lapsed(e, &case) || cases::answer_late(e, &case) {' 'if false {'
check "only one open case that is not from a court" cases.rs 'panic_with_error!(e, Error::AlreadyOpen);' ''
check "a won appeal stops a new freeze" cases.rs 'panic_with_error!(e, Error::Cleared);' ''
check "one officer cannot protect a holder" cases.rs '&& case.order.is_some();' ';'
check "a silent reviewer is waited for only so long" lib.rs 'panic_with_error!(e, Error::AnswerNotLate);' ''
check "a late answer cannot uphold a freeze" lib.rs 'panic_with_error!(e, Error::AnswerTooLate);' ''
check "a court order does not wait for the reviewer" cases.rs '|| case.court {' '{'
check "a freeze with no order is never overdue" cases.rs 'if case.order.is_none() || case.court {' 'if case.court {'
check "the reviewer's time starts with the order" cases.rs 'case.appealed_at.max(case.ordered_at)' 'case.appealed_at'
check "nothing is upheld before there is an order" lib.rs 'if upheld && case.order.is_none() {' 'if false {'
check "a confirmed case still counts as the one open case" lib.rs $'if court {\n            let mut standing' $'if true {\n            let mut standing'
check "a court case closing frees no other place" cases.rs $'if !case.court {\n        standing.ordinary = None;' $'if true {\n        standing.ordinary = None;'
check "nobody without a case counts as going around" lib.rs $'cases::standing(e, &holder).open > 0\n            && matches' 'matches'
check "a confirmed case stops counting down" lib.rs 'case.expires_at = 0;' ''
check "the role goes back only to the issuer" lib.rs $'panic_with_error!(e, Error::NotTheIssuer);\n        }\n        StellarAssetClient' $'}\n        StellarAssetClient'

check "only the issuer can hold a holder" lib.rs $'panic_with_error!(e, Error::NotTheIssuer);\n        }\n        issuer.require_auth();' $'}\n        issuer.require_auth();'
check "the issuer must sign a hold" lib.rs 'issuer.require_auth();' ''
check "a hold is only for a holder under a case" holds.rs 'panic_with_error!(e, Error::NoOpenCase);' ''
check "a hold keeps the holder stopped" cases.rs 'last && !holds::outlasts_the_cases(e, &case.holder, config.emergency_window);' 'last;'
check "a hold's time starts at the last close" holds.rs 'until: 0,' 'until: 1,'
check "a hold is not lifted early" holds.rs 'panic_with_error!(e, Error::NotExpired);' ''
check "a hold is not lifted under a case" holds.rs 'panic_with_error!(e, Error::CasesOpen);' ''
check "a hold that is over ends at the next close" holds.rs $'    end(e, holder);\n    false' $'    true'
check "a held holder can be put under a new case" cases.rs '&& holds::get(e, &case.holder).is_none()' ''
check "a holder held twice is counted once" holds.rs 'if get(e, &holder).is_none() {' 'if true {'
check "no hand-back while a hold is pending" lib.rs 'panic_with_error!(e, Error::HoldsPending);' ''

exit $missed
