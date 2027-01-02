#!/usr/bin/env bash
# Runs the whole story on Stellar testnet with throwaway keys and test tokens.
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
export STELLAR_NETWORK=testnet
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT/contracts/freeze" || exit 1
LOG=$ROOT/testnet-run.log
: > "$LOG"
say() { echo "$*" | tee -a "$LOG"; }
die() { say "STOPPED: $*"; exit 1; }
WINDOW=90
COOLDOWN=180
ANSWER=100
U=10000000 # stroops in one unit

stellar contract build >/tmp/cf-build.log 2>&1 || { tail -20 /tmp/cf-build.log; die build; }
WASM=$CARGO_TARGET_DIR/wasm32v1-none/release/casefreeze.wasm
say "wasm: $(stat -c %s "$WASM") bytes"

# Seven accounts, funded at the same time.
RUN=cf$(date +%s)
for n in issuer one two three reviewer holder other; do
  stellar keys generate "$RUN-$n" --fund >/tmp/$RUN-$n.log 2>&1 &
done
wait
addr() { stellar keys address "$RUN-$1"; }
ISSUER=$(addr issuer); ONE=$(addr one); TWO=$(addr two); THREE=$(addr three); REVIEWER=$(addr reviewer); HOLDER=$(addr holder); OTHER=$(addr other)
ASSET="FAIR:$ISSUER"
say "issuer: $ISSUER"; say "holder: $HOLDER"

# tx <label> <command>: must succeed.
tx() { local l=$1; shift; out=$("$@" 2>&1) || { say "$out"; die "$l"; }; say "ok      $l"; }
# refused <expected error> <label> <command>: must fail, and for that reason.
refused() {
  local want=$1 l=$2; shift 2
  # A dropped connection is tried again. That is safe here, since a refused call changes nothing.
  for try in 1 2 3 4; do
    out=$("$@" 2>&1) && die "$l was allowed"
    echo "$out" | grep -qE 'client error|timed out|Timeout' || break
    sleep 8
  done
  echo "$out" | grep -qF "$want" || { say "$out"; die "$l failed, but not with $want"; }
  say "refused $l -> $want"
}

tx "issuer can freeze holders" stellar tx new set-options --source "$RUN-issuer" --set-revocable
tx "holder trusts FAIR" stellar tx new change-trust --source "$RUN-holder" --line "$ASSET"
tx "other trusts FAIR" stellar tx new change-trust --source "$RUN-other" --line "$ASSET"
tx "holder receives 1000 units" stellar tx new payment --source "$RUN-issuer" --destination "$HOLDER" --asset "$ASSET" --amount $((1000*U))
# A standing sell offer made BEFORE any freeze.
tx "holder offers 100 FAIR for XLM" stellar tx new manage-sell-offer --source "$RUN-holder" --selling "$ASSET" --buying native --amount $((100*U)) --price 1:1

SAC=$(stellar contract asset deploy --asset "$ASSET" --source "$RUN-issuer" 2>/tmp/$RUN-sac.log) || { cat /tmp/$RUN-sac.log; die "asset contract"; }
say "asset contract: $SAC"
# deploy_rules <officer...>: a rules contract with these officers, its address in RULES.
deploy_rules() {
  local officers; officers=$(printf ',"%s"' "$@")
  RULES=$(stellar contract deploy --wasm "$WASM" --source "$RUN-issuer" -- --token "$SAC" --officers "[${officers:1}]" --reviewer "$REVIEWER" --emergency_window $WINDOW --cooldown $COOLDOWN --answer_time $ANSWER 2>/tmp/$RUN-rules.log) || { cat /tmp/$RUN-rules.log; die "rules contract"; }
}
deploy_rules "$ONE" "$TWO" "$THREE"
say "rules contract: $RULES"
tx "asset admin handed to the rules contract" stellar contract invoke --id "$SAC" --source "$RUN-issuer" -- set_admin --new_admin "$RULES"

call() { local who=$1; shift; stellar contract invoke --id "$RULES" --source "$RUN-$who" --send=yes -- "$@"; }
read_() { stellar contract invoke --id "$RULES" --source "$RUN-other" --send=no -- "$@" 2>/dev/null; }
h() { printf '%s' "$1" | sha256sum | cut -c1-64; }
pay() { stellar tx new payment --source "$RUN-holder" --destination "$OTHER" --asset "$ASSET" --amount $U; }
horizon() { curl -s -m 30 "https://horizon-testnet.stellar.org/accounts/$HOLDER$1"; } # used only to report what happened
fair() { horizon "" | python3 -c 'import sys,json; print(next(b["balance"] for b in json.load(sys.stdin)["balances"] if b.get("asset_code")=="FAIR"))'; }
offers() { horizon /offers | python3 -c 'import sys,json; r=json.load(sys.stdin)["_embedded"]["records"]; print([o["amount"] for o in r])'; }
flags() { stellar tx new set-trustline-flags --source "$RUN-issuer" --trustor "$HOLDER" --asset "$ASSET" "$@"; }
# open <label> <command>: a call that returns a new case number, kept in ID.
open() { local l=$1; shift; ID=$("$@" 2>/tmp/$RUN-open.log) || { cat /tmp/$RUN-open.log; die "$l"; }; say "ok      $l: case $ID"; }
# Officer one sends the call; officer two is named by key alias so the CLI can add their signature.
ordered() { call one freeze_with_order --officer "$ONE" --second "$RUN-two" --holder "$HOLDER" --reason "$(h "$1")" --order "$(h "order $1")" --court "$2"; }
two_release() { call one release --officer "$ONE" --second "$RUN-two" --case_id "$1"; }

# recorded <case> <ending number> <meaning>: the stored case must say how it ended.
recorded() {
  out=$(read_ case --case_id "$1")
  echo "$out" | grep -qF "\"ending\":$2" || { say "$out"; die "case $1 is not recorded as $3"; }
  say "ok      case $1 is recorded as $3"
}

say "--- one officer, emergency"
tx "holder can send before any freeze" pay
refused 'Error(Contract, #2)' "a stranger freezing" call other freeze --officer "$OTHER" --holder "$HOLDER" --reason "$(h x)"
FIRST_AT=$(date +%s)
open "officer one froze the holder" call one freeze --officer "$ONE" --holder "$HOLDER" --reason "$(h 'reason 1')"
refused 'SrcNotAuthorized' "frozen holder sending" pay
before=$(fair)
if out=$(stellar tx new manage-buy-offer --source "$RUN-other" --selling native --buying "$ASSET" --amount $((10*U)) --price 1:1 2>&1); then
  say "FINDING buying from the frozen holder's old offer was accepted"
else
  say "FINDING buying from the frozen holder's old offer failed: $(echo "$out" | head -3)"
fi
sleep 6
say "frozen holder's FAIR before $before, after $(fair); offer left: $(offers)"
refused 'Error(Contract, #8)' "lifting before the window ends" call other release_expired --case_id "$ID"
tx "holder appeals before there is an order" call holder appeal --case_id "$ID" --appeal "$(h 'appeal 1')"
refused 'Error(Contract, #14)' "upholding a freeze that has no order" call reviewer decide --case_id "$ID" --upheld true --decision "$(h 'decision 1')"
say "waiting $WINDOW s for the unconfirmed freeze to expire"; sleep $((WINDOW + 10))
refused 'Error(Contract, #7)' "confirming after the window" call two confirm --officer "$TWO" --case_id "$ID" --order "$(h o)" --court false
tx "anyone lifts the expired freeze" call other release_expired --case_id "$ID"
recorded 1 1 "expired"
tx "holder can send again" pay
refused 'Error(Contract, #13)' "one officer freezing the same holder again" call one freeze --officer "$ONE" --holder "$HOLDER" --reason "$(h again)"

say "--- two officers, appeal accepted"
open "two officers freeze with an order" ordered "reason 2" false
tx "holder appeals" call holder appeal --case_id "$ID" --appeal "$(h 'appeal 2')"
tx "reviewer accepts the appeal" call reviewer decide --case_id "$ID" --upheld false --decision "$(h 'decision 2')"
tx "holder can send after the appeal" pay
CLEARED_AT=$(date +%s)
recorded 2 4 "closed by an accepted appeal"
refused 'Error(Contract, #21)' "freezing again after the holder won" ordered "again" false
tx "anyone renews the storage of case 2" call other keep_alive --case_id 2

say "--- court order, reviewer disagrees"
open "two officers freeze with a court order" ordered "reason 3" true
tx "holder appeals" call holder appeal --case_id "$ID" --appeal "$(h 'appeal 3')"
tx "reviewer records disagreement" call reviewer decide --case_id "$ID" --upheld false --decision "$(h 'decision 3')"
refused 'SrcNotAuthorized' "holder sending while the court order stands" pay
refused 'Error(Contract, #6)' "one officer releasing it" call one withdraw --officer "$ONE" --case_id "$ID"
tx "two officers release it" two_release "$ID"
recorded "$ID" 3 "released by two officers"
tx "holder can send again" pay

say "--- full revoke by the issuer"
left=$((CLEARED_AT + COOLDOWN + 15 - $(date +%s)))
if [ "$left" -gt 0 ]; then say "waiting $left s until the won appeal no longer protects the holder"; sleep "$left"; fi
open "two officers freeze with an order" ordered "reason 4" false
refused 'Error(Contract, #20)' "opening a second case beside it" ordered "second" false
say "offers while frozen by the rules: $(offers)"
tx "issuer also fully revokes" flags --clear-authorize-to-maintain-liabilities
sleep 6
say "offers after the full revoke: $(offers); FAIR still held: $(fair)"
tx "holder appeals" call holder appeal --case_id "$ID" --appeal "$(h 'appeal 4')"
tx "reviewer refuses the appeal" call reviewer decide --case_id "$ID" --upheld true --decision "$(h 'decision 4')"
refused 'SrcNotAuthorized' "holder sending after losing the appeal" pay
tx "two officers release after a full revoke" two_release "$ID"
tx "holder can send again" pay

say "--- the issuer also stops the holder for a reason of its own, and holds it"
# hold <who signs> <address named as issuer>
hold() { call "$1" hold --issuer "$2" --holder "$HOLDER" --reason "$(h 'other reason')"; }
open "two officers freeze with an order" ordered "reason 6" false
tx "issuer fully revokes, for its own reason" flags --clear-authorize-to-maintain-liabilities
refused 'Error(Contract, #24)' "an officer holding the holder" hold one "$ONE"
tx "issuer records a hold" hold issuer "$ISSUER"
tx "two officers release the case" two_release "$ID"
recorded "$ID" 3 "released by two officers"
refused 'SrcNotAuthorized' "held holder sending after the release" pay
refused 'Error(Contract, #8)' "lifting the hold early" call other release_held --holder "$HOLDER"
refused 'Error(Contract, #27)' "handing back while a hold is pending" call reviewer hand_back --officer "$RUN-one" --second "$RUN-two" --new_admin "$ISSUER"
say "waiting $WINDOW s for the hold to end"; sleep $((WINDOW + 10))
refused 'SrcNotAuthorized' "held holder sending before anyone lifts the hold" pay
tx "anyone lifts the hold that is over" call other release_held --holder "$HOLDER"
tx "holder can send again" pay
refused 'Error(Contract, #25)' "lifting a hold that is gone" call other release_held --holder "$HOLDER"

say "--- a frozen holder deletes the trustline"
trust() { stellar tx new change-trust --source "$RUN-holder" --line "$ASSET" "$@"; }
# bypassed_is <true|false> <label>
bypassed_is() { out=$(read_ bypassed --holder "$HOLDER"); [ "$out" = "$1" ] || die "$2: bypassed is '$out'"; say "ok      $2 (bypassed: $out)"; }
balance() { stellar contract invoke --id "$SAC" --source "$RUN-other" --send=no -- balance --id "$HOLDER" 2>/dev/null | tr -d '"'; }
tx "holder sends everything away" stellar tx new payment --source "$RUN-holder" --destination "$OTHER" --asset "$ASSET" --amount "$(balance)"
open "two officers freeze with an order" ordered "reason 7" false
tx "holder deletes the empty trustline" trust --limit 0
bypassed_is false "no trustline, nothing to use"
tx "holder adds it again" trust
bypassed_is true "the new trustline is not frozen"
tx "one officer applies the case again" call one refreeze --officer "$ONE" --case_id "$ID"
bypassed_is false "frozen again"
tx "holder deletes the trustline again" trust --limit 0
tx "two officers can still release the case" two_release "$ID"
tx "holder adds the trustline back" trust

say "--- cooldown over, then going around the rules"
left=$((FIRST_AT + WINDOW + COOLDOWN + 15 - $(date +%s)))
if [ "$left" -gt 0 ]; then say "waiting $left s for the cooldown"; sleep "$left"; fi
open "officer one can freeze alone again" call one freeze --officer "$ONE" --holder "$HOLDER" --reason "$(h 'reason 5')"
refused 'Error(Contract, #6)' "the same officer confirming" call one confirm --officer "$ONE" --case_id "$ID" --order "$(h o)" --court false
tx "officer two attaches an order" call two confirm --officer "$TWO" --case_id "$ID" --order "$(h 'order 5')" --court false
say "bypassed before the issuer acts: $(read_ bypassed --holder "$HOLDER")"
tx "issuer unfreezes with its own key, going around the rules" flags --set-authorize --clear-authorize-to-maintain-liabilities
say "bypassed after: $(read_ bypassed --holder "$HOLDER")"
say "cases recorded: $(read_ case_count)"

say "--- officer two loses the key: from here only one and three sign"
say "--- handing the admin role back"
hand() { call reviewer hand_back --officer "$RUN-one" --second "$RUN-three" --new_admin "$ISSUER"; }
refused 'Error(Contract, #19)' "handing back while a case is open" hand
tx "the two officers who are left release the case" call one release --officer "$ONE" --second "$RUN-three" --case_id "$ID"

say "--- the reviewer does not answer"
tx "holder receives 100 units again" stellar tx new payment --source "$RUN-issuer" --destination "$HOLDER" --asset "$ASSET" --amount $((100*U))
silent() { call one freeze_with_order --officer "$ONE" --second "$RUN-three" --holder "$HOLDER" --reason "$(h "$1")" --order "$(h "order $1")" --court false; }
open "two officers freeze with an order" silent "reason 8"
tx "holder appeals" call holder appeal --case_id "$ID" --appeal "$(h 'appeal 8')"
refused 'Error(Contract, #23)' "releasing before the reviewer's time has passed" call other release_unanswered --case_id "$ID"
say "waiting $ANSWER s for the reviewer's time to pass"; sleep $((ANSWER + 10))
refused 'Error(Contract, #22)' "the reviewer upholding too late" call reviewer decide --case_id "$ID" --upheld true --decision "$(h late)"
tx "anyone releases the unanswered holder" call other release_unanswered --case_id "$ID"
recorded "$ID" 5 "released because nobody answered"
SILENT=$ID
tx "holder can send again" pay
refused 'Error(Contract, #21)' "freezing again straight away" silent "again"
hand_elsewhere() { call reviewer hand_back --officer "$RUN-one" --second "$RUN-three" --new_admin "$OTHER"; }
refused 'Error(Contract, #24)' "handing the role to somebody who did not issue the asset" hand_elsewhere
tx "two officers and the reviewer hand the role back" hand
ADMIN=$(stellar contract invoke --id "$SAC" --source "$RUN-other" --send=no -- admin 2>/dev/null | tr -d '"')
[ "$ADMIN" = "$ISSUER" ] || die "admin is $ADMIN, not the issuer"
say "ok      the issuer is the admin again"

say "--- new officers: a new contract, since the people in one never change"
OLD=$RULES
deploy_rules "$ONE" "$THREE" "$OTHER"
say "rules contract: $RULES"
tx "asset admin handed to the new contract" stellar contract invoke --id "$SAC" --source "$RUN-issuer" -- set_admin --new_admin "$RULES"
open "the new officer freezes the holder" call other freeze --officer "$OTHER" --holder "$HOLDER" --reason "$(h 'reason 9')"
refused 'SrcNotAuthorized' "frozen holder sending" pay
refused 'Error(Contract, #2)' "officer two acting on the new contract" call two withdraw --officer "$TWO" --case_id "$ID"
tx "the new officer withdraws it" call other withdraw --officer "$OTHER" --case_id "$ID"
tx "holder can send again" pay
RULES=$OLD
recorded "$SILENT" 5 "released because nobody answered, still in the old contract"
say "DONE"
