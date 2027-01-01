#!/usr/bin/env bash
# Can a holder under an open case still move tokens, by deleting their empty trustline and adding it again?
# Tried on testnet with throwaway keys and test tokens, against real deployments of the rules contract, under an
# issuer that approves new trustlines by hand and one that does not. It stops if any result differs from what
# docs/TRUSTLINE_ESCAPE.md says.
#
#   bash scripts/trustline-escape.sh      needs the Stellar CLI, Rust, curl and python3, on Linux or WSL
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
export STELLAR_NETWORK=testnet
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT/contracts/freeze" || exit 1
HORIZON=https://horizon-testnet.stellar.org
U=10000000 # stroops in one unit
RUN=te$(date +%s)
die() { echo "STOPPED: $*" >&2; exit 1; }

# plain and strict are the two issuers. h1 to h3 hold plain's token, s1 and s3 hold strict's.
people="plain strict one two reviewer safe friend h1 h2 h3 s1 s3"
cleanup() { for n in $people; do stellar keys rm "$RUN-$n" --force >/dev/null 2>&1; rm -f "/tmp/$RUN-$n.log"; done; }
trap cleanup EXIT

stellar contract build >"/tmp/$RUN-build.log" 2>&1 || { tail -20 "/tmp/$RUN-build.log"; die build; }
WASM=$CARGO_TARGET_DIR/wasm32v1-none/release/casefreeze.wasm
echo "wasm     sha256 $(sha256sum "$WASM" | cut -c1-64)"

for n in $people; do stellar keys generate "$RUN-$n" --fund >"/tmp/$RUN-$n.log" 2>&1 & done
wait
addr() { stellar keys address "$RUN-$1"; }
for n in $people; do
  curl -sf -m 30 "$HORIZON/accounts/$(addr "$n")" >/dev/null || die "account $n was not funded"
done
PLAIN="FAIR:$(addr plain)"
STRICT="FAIR:$(addr strict)"

lost='client error|timed out|Timeout|connection|TransactionSubmissionTimeout'
# ok <what> <command>: must succeed. Tried again only when the network did not answer.
ok() {
  local what=$1 out; shift
  for _ in 1 2 3 4; do
    out=$("$@" 2>&1) && { echo "allowed  $what"; return 0; }
    echo "$out" | grep -qE "$lost" || break
    sleep 8
  done
  echo "$out" | tail -5 >&2; die "$what"
}
# no <reason> <what> <command>: must fail, and for that reason.
no() {
  local want=$1 what=$2 out; shift 2
  for _ in 1 2 3 4; do
    out=$("$@" 2>&1) && die "$what was allowed"
    echo "$out" | grep -qF "$want" && { echo "refused  $what ($want)"; return 0; }
    echo "$out" | grep -qE "$lost" || break
    sleep 8
  done
  die "$what failed for another reason: $(echo "$out" | tail -5)"
}
# sent <who> [<results>]: the last transaction that account sent, whether it worked or not. A failed one shows what
# the network recorded for each operation, which must include <results>.
sent() {
  local who=$1 want=${2:-} t hash worked xdr got
  sleep 6
  t=$(curl -sf -m 30 "$HORIZON/accounts/$(addr "$who")/transactions?order=desc&limit=1&include_failed=true" |
    python3 -c 'import sys,json; t=json.load(sys.stdin)["_embedded"]["records"][0]; print(t["hash"], "worked" if t["successful"] else "failed", t["result_xdr"])') ||
    die "could not read the transactions of $who"
  read -r hash worked xdr <<<"$t"
  echo "         tx $hash $worked"
  [ "$worked" = failed ] || { [ -z "$want" ] || die "that transaction worked"; return 0; }
  got=$(stellar xdr decode --type TransactionResult --input single-base64 --output json <<<"$xdr" |
    python3 -c 'import sys,json; print(" ".join(f"{k}:{v}" for o in json.load(sys.stdin)["result"]["tx_failed"] for k,v in o["op_inner"].items()))') ||
    die "could not decode the result of $hash"
  echo "         $got"
  [[ $got == *"$want"* ]] || die "expected $want"
}
# line <who> <asset>: the holder's trustline as Horizon shows it.
line() {
  sleep 6
  curl -sf -m 30 "$HORIZON/accounts/$(addr "$1")" | python3 -c '
import sys, json
code, issuer = sys.argv[1].split(":")
for b in json.load(sys.stdin)["balances"]:
    if b.get("asset_code") == code and b.get("asset_issuer") == issuer:
        yn = lambda k: "yes" if b.get(k) else "no"
        print("balance", b["balance"], "| can send:", yn("is_authorized"), "| may keep offers:", yn("is_authorized_to_maintain_liabilities"))
        break
else:
    print("no trustline")' "$2" || die "could not read the account of $1"
}
# expect <who> <asset> <line>: the trustline must be exactly this.
expect() {
  local got
  got=$(line "$1" "$2")
  [ "$got" = "$3" ] || die "$1 has: $got, expected: $3"
  echo "state    $1: $got"
}
FROZEN="can send: no | may keep offers: no"
OPEN="can send: yes | may keep offers: yes"

trust() { stellar tx new change-trust --source "$RUN-$1" --line "$2"; }
drop() { stellar tx new change-trust --source "$RUN-$1" --line "$2" --limit 0; }
pay() { stellar tx new payment --source "$RUN-$1" --destination "$(addr "$2")" --asset "$3" --amount "$4"; }
# The second flag is cleared too, in case the line has it: Stellar refuses a line that is both authorized and
# "may keep offers".
approve() { stellar tx new set-trustline-flags --source "$RUN-$1" --trustor "$(addr "$2")" --asset "$3" --set-authorize --clear-authorize-to-maintain-liabilities; }
full_revoke() { stellar tx new set-trustline-flags --source "$RUN-$1" --trustor "$(addr "$2")" --asset "$3" --clear-authorize --clear-authorize-to-maintain-liabilities; }
claim() { stellar tx new claim-claimable-balance --source "$RUN-$1" --balance-id "$2"; }
finish() { stellar tx sign --sign-with-key "$RUN-$1" | stellar tx send; }
# All in one transaction, so that nothing can happen in between: delete the line, add it, claim, pay it away.
escape() {
  stellar tx new change-trust --source "$RUN-$1" --line "$2" --limit 0 --inclusion-fee 1000 --build-only |
    stellar tx op add change-trust --source "$RUN-$1" --line "$2" |
    stellar tx op add claim-claimable-balance --source "$RUN-$1" --balance-id "$3" |
    stellar tx op add payment --source "$RUN-$1" --destination "$(addr safe)" --asset "$2" --amount $((100 * U)) |
    finish "$1"
}
# The same for a holder who has no line: add it, claim, pay it away.
return_and_take() {
  stellar tx new change-trust --source "$RUN-$1" --line "$2" --inclusion-fee 1000 --build-only |
    stellar tx op add claim-claimable-balance --source "$RUN-$1" --balance-id "$3" |
    stellar tx op add payment --source "$RUN-$1" --destination "$(addr safe)" --asset "$2" --amount $((100 * U)) |
    finish "$1"
}
# The issuer puts one stroop on a frozen line, in one transaction: allow, pay, revoke again.
pin() {
  stellar tx new set-trustline-flags --source "$RUN-$1" --trustor "$(addr "$2")" --asset "$3" --set-authorize --inclusion-fee 1000 --build-only |
    stellar tx op add payment --source "$RUN-$1" --destination "$(addr "$2")" --asset "$3" --amount 1 |
    stellar tx op add set-trustline-flags --source "$RUN-$1" --trustor "$(addr "$2")" --asset "$3" --clear-authorize --clear-authorize-to-maintain-liabilities |
    finish "$1"
}
# balance_of <who> <asset> <claimants>: the ID of the claimable balance with that many claimants.
balance_of() {
  sleep 6
  curl -sf -m 30 "$HORIZON/claimable_balances?claimant=$(addr "$1")&asset=$2&limit=10" |
    python3 -c 'import sys,json; print(next(r["id"][8:] for r in json.load(sys.stdin)["_embedded"]["records"] if len(r["claimants"]) == int(sys.argv[1])))' "$3" ||
    die "no claimable balance for $1"
}
park() { stellar tx new create-claimable-balance --source "$RUN-$1" --asset "$2" --amount $((100 * U)) --claimant "$(addr "$1")"; }
park_shared() { stellar tx new create-claimable-balance --source "$RUN-$1" --asset "$2" --amount $((100 * U)) --claimant "$(addr "$1")" --claimant "$(addr friend)"; }

echo "== setup"
ok "plain can freeze" stellar tx new set-options --source "$RUN-plain" --set-revocable
ok "strict can freeze and approves new trustlines" stellar tx new set-options --source "$RUN-strict" --set-revocable --set-required
for who in safe friend h1 h2 h3; do
  ok "$who accepts plain's token" trust "$who" "$PLAIN"
done
for who in safe friend s1 s3; do
  ok "$who accepts strict's token" trust "$who" "$STRICT"
  ok "strict approves $who" approve strict "$who" "$STRICT"
done
# Each holder receives tokens and parks them in a claimable balance, leaving an empty line. Anyone can do this
# before a freeze.
for who in h1 h2 h3; do
  ok "$who receives 100" pay plain "$who" "$PLAIN" $((100 * U))
  ok "$who parks them" park "$who" "$PLAIN"
done
ok "s1 receives 200" pay strict s1 "$STRICT" $((200 * U))
ok "s1 parks 100 for themself" park s1 "$STRICT"
ok "s1 parks 100 for themself or a friend" park_shared s1 "$STRICT"
ok "s3 receives 100" pay strict s3 "$STRICT" $((100 * U))
ok "s3 parks them" park s3 "$STRICT"
H1=$(balance_of h1 "$PLAIN" 1); H2=$(balance_of h2 "$PLAIN" 1); H3=$(balance_of h3 "$PLAIN" 1)
S1=$(balance_of s1 "$STRICT" 1); SHARED=$(balance_of s1 "$STRICT" 2); S3=$(balance_of s3 "$STRICT" 1)

# deploy <issuer> <asset>: the asset contract and a rules contract that is its admin, its address in RULES.
deploy() {
  local sac
  sac=$(stellar contract asset deploy --asset "$2" --source "$RUN-$1" 2>"/tmp/$RUN-$1.log") || die "asset contract: $(tail -3 "/tmp/$RUN-$1.log")"
  RULES=$(stellar contract deploy --wasm "$WASM" --source "$RUN-$1" -- --token "$sac" --officers "[\"$(addr one)\",\"$(addr two)\"]" \
    --reviewer "$(addr reviewer)" --emergency_window 259200 --cooldown 604800 --answer_time 1209600 2>"/tmp/$RUN-$1.log") ||
    die "rules contract: $(tail -3 "/tmp/$RUN-$1.log")"
  ok "$1 hands the token to the rules contract" stellar contract invoke --id "$sac" --source "$RUN-$1" -- set_admin --new_admin "$RULES"
  echo "         rules contract $RULES"
}
deploy plain "$PLAIN"; PLAIN_RULES=$RULES
deploy strict "$STRICT"; STRICT_RULES=$RULES

call() { local rules=$1 who=$2; shift 2; stellar contract invoke --id "$rules" --source "$RUN-$who" --send=yes -- "$@"; }
ask() { local rules=$1; shift; stellar contract invoke --id "$rules" --source "$RUN-safe" --send=no -- "$@" 2>/dev/null | tr -d '"'; }
h() { printf '%s' "$1" | sha256sum | cut -c1-64; }
open_case() { call "$1" one freeze_with_order --officer "$(addr one)" --second "$RUN-two" --holder "$(addr "$2")" --reason "$(h "reason $2")" --order "$(h "order $2")" --court false; }
# freeze <rules> <issuer> <holder> <asset>: the case, then the issuer's full revoke, as the kit does it.
freeze() {
  ok "two officers open a case on $3" open_case "$1" "$3"
  ok "$2 revokes $3 fully" full_revoke "$2" "$3" "$4"
  expect "$3" "$4" "balance 0.0000000 | $FROZEN"
}
still() {
  local n; n=$(ask "$1" open_cases --holder "$(addr "$2")")
  [ "$n" = 1 ] || die "$2 has $n open cases, expected 1"
  echo "record   $2: 1 case open, bypassed: $(ask "$1" bypassed --holder "$(addr "$2")")"
}

echo "== 1. issuer does not approve new trustlines: delete, add, claim and pay in one transaction"
freeze "$PLAIN_RULES" plain h1 "$PLAIN"
ok "h1 deletes the line, adds it, claims 100 and pays them away" escape h1 "$PLAIN" "$H1"
sent h1
expect h1 "$PLAIN" "balance 0.0000000 | $OPEN"
expect safe "$PLAIN" "balance 100.0000000 | $OPEN"
still "$PLAIN_RULES" h1

echo "== 2. the same issuer, with one stroop left on the frozen line"
freeze "$PLAIN_RULES" plain h2 "$PLAIN"
ok "plain allows, pays h2 one stroop and revokes, in one transaction" pin plain h2 "$PLAIN"
sent plain
expect h2 "$PLAIN" "balance 0.0000001 | $FROZEN"
no InvalidLimit "h2 tries the same transaction" escape h2 "$PLAIN" "$H2"
sent h2 "change_trust:invalid_limit"
no NotAuthorized "h2 claims into the frozen line" claim h2 "$H2"
no SrcNotAuthorized "h2 sends the stroop away" pay h2 safe "$PLAIN" 1
expect h2 "$PLAIN" "balance 0.0000001 | $FROZEN"
still "$PLAIN_RULES" h2
ok "two officers release h2" call "$PLAIN_RULES" one release --officer "$(addr one)" --second "$RUN-two" --case_id 2
expect h2 "$PLAIN" "balance 0.0000001 | $OPEN"
ok "h2 claims what was parked, once released" claim h2 "$H2"
expect h2 "$PLAIN" "balance 100.0000001 | $OPEN"

echo "== 3. the same issuer, and the holder deletes the line before the freeze"
ok "h3 deletes the empty line" drop h3 "$PLAIN"
no "Error(Contract, #13)" "two officers open a case on h3" open_case "$PLAIN_RULES" h3
ok "h3 adds the line, claims 100 and pays them away" return_and_take h3 "$PLAIN" "$H3"
sent h3
expect safe "$PLAIN" "balance 200.0000000 | $OPEN"

echo "== 4. issuer approves new trustlines: the same transaction"
freeze "$STRICT_RULES" strict s1 "$STRICT"
no NotAuthorized "s1 deletes the line, adds it, claims and pays" escape s1 "$STRICT" "$S1"
sent s1 "change_trust:success change_trust:success claim_claimable_balance:not_authorized"
expect s1 "$STRICT" "balance 0.0000000 | $FROZEN"

echo "== 5. the same issuer, one step at a time"
ok "s1 deletes the empty line" drop s1 "$STRICT"
ok "s1 adds it again" trust s1 "$STRICT"
expect s1 "$STRICT" "balance 0.0000000 | $FROZEN"
no NotAuthorized "s1 claims before anyone approves the new line" claim s1 "$S1"
ok "an officer applies the case again" call "$STRICT_RULES" one refreeze --officer "$(addr one)" --case_id 1
expect s1 "$STRICT" "balance 0.0000000 | $FROZEN"
no NotAuthorized "s1 claims after that" claim s1 "$S1"

echo "== 6. what approval of new trustlines does not cover"
ok "the friend claims the shared balance while the case is open" claim friend "$SHARED"
sent friend
expect friend "$STRICT" "balance 100.0000000 | $OPEN"
ok "strict approves the new line with its own key, outside any case" approve strict s1 "$STRICT"
ok "s1 claims 100" claim s1 "$S1"
ok "s1 pays them away" pay s1 safe "$STRICT" $((100 * U))
sent s1
expect safe "$STRICT" "balance 100.0000000 | $OPEN"
still "$STRICT_RULES" s1

echo "== 7. the strict issuer, and the holder deletes the line before the freeze"
ok "s3 deletes the empty line" drop s3 "$STRICT"
no "Error(Contract, #13)" "two officers open a case on s3" open_case "$STRICT_RULES" s3
no NotAuthorized "s3 adds the line, claims and pays" return_and_take s3 "$STRICT" "$S3"
sent s3 "change_trust:success claim_claimable_balance:not_authorized"
echo "DONE"
