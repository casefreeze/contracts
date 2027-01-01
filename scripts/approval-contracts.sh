#!/usr/bin/env bash
# If an issuer requires approval and has handed the token to the rules contract, can a new contract holder (a vault,
# a smart wallet) still be approved? Tried on testnet with throwaway keys, a test token and the test holder
# contract. It stops if any result differs from what docs/GUARANTEES.md says.
#
#   bash scripts/approval-contracts.sh      needs the Stellar CLI, Rust and curl, on Linux or WSL
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/casefreeze-target}
export STELLAR_NETWORK=testnet
ROOT=$(cd "$(dirname "$0")/.." && pwd)
RUN=ac$(date +%s)
die() { echo "STOPPED: $*" >&2; exit 1; }

people="issuer one two reviewer person"
cleanup() { for n in $people; do stellar keys rm "$RUN-$n" --force >/dev/null 2>&1; done; rm -f "/tmp/$RUN.log"; }
trap cleanup EXIT

for c in freeze test-holder; do
  (cd "$ROOT/contracts/$c" && stellar contract build) >"/tmp/$RUN.log" 2>&1 || { tail -20 "/tmp/$RUN.log"; die "build $c"; }
done
WASM=$CARGO_TARGET_DIR/wasm32v1-none/release

for n in $people; do stellar keys generate "$RUN-$n" --fund >/dev/null 2>&1 & done
wait
addr() { stellar keys address "$RUN-$1"; }
for n in $people; do
  curl -sf -m 30 "https://horizon-testnet.stellar.org/accounts/$(addr "$n")" >/dev/null || die "account $n was not funded"
done
ASSET="FAIR:$(addr issuer)"

lost='client error|timed out|Timeout|connection|TransactionSubmissionTimeout'
ok() {
  local what=$1 out; shift
  for _ in 1 2 3 4; do
    out=$("$@" 2>&1) && { echo "allowed  $what"; return 0; }
    echo "$out" | grep -qE "$lost" || break
    sleep 8
  done
  echo "$out" | tail -5 >&2; die "$what"
}
no() {
  local want=$1 what=$2 out; shift 2
  for _ in 1 2 3 4; do
    out=$("$@" 2>&1) && die "$what was allowed"
    echo "$out" | grep -qF "$want" && { echo "refused  $what ($want)"; return 0; }
    echo "$out" | grep -qE "$lost" || break
    sleep 8
  done
  die "$what failed for another reason: $(echo "$out" | head -8)"
}
deploy() { stellar contract deploy --wasm "$1" --source "$RUN-issuer" "${@:2}" 2>"/tmp/$RUN.log" || die "deploy: $(tail -3 "/tmp/$RUN.log")"; }
call() { local id=$1 who=$2; shift 2; stellar contract invoke --id "$id" --source "$RUN-$who" --send=yes -- "$@"; }
approved() { stellar contract invoke --id "$SAC" --source "$RUN-person" --send=no -- authorized --id "$1" 2>/dev/null; }

ok "the issuer can freeze and approves new holders" stellar tx new set-options --source "$RUN-issuer" --set-revocable --set-required
ok "a person accepts the token" stellar tx new change-trust --source "$RUN-person" --line "$ASSET"
ok "the issuer approves them" stellar tx new set-trustline-flags --source "$RUN-issuer" --trustor "$(addr person)" --asset "$ASSET" --set-authorize
ok "and sends them 100" stellar tx new payment --source "$RUN-issuer" --destination "$(addr person)" --asset "$ASSET" --amount 1000000000
SAC=$(stellar contract asset deploy --asset "$ASSET" --source "$RUN-issuer" 2>"/tmp/$RUN.log") || die "asset contract: $(tail -3 "/tmp/$RUN.log")"
OLD=$(deploy "$WASM/test_holder.wasm")
NEW=$(deploy "$WASM/test_holder.wasm")
ok "the issuer approves one vault while it is still the admin" call "$SAC" issuer set_authorized --id "$OLD" --authorize true
RULES=$(deploy "$WASM/casefreeze.wasm" -- --token "$SAC" --officers "[\"$(addr one)\",\"$(addr two)\"]" \
  --reviewer "$(addr reviewer)" --emergency_window 259200 --cooldown 604800 --answer_time 1209600)
ok "the issuer hands the token to the rules contract" call "$SAC" issuer set_admin --new_admin "$RULES"
echo "         asset contract $SAC"
echo "         rules contract $RULES"

ok "the approved vault receives 10" call "$SAC" person transfer --from "$(addr person)" --to "$OLD" --amount 100000000
[ "$(approved "$NEW")" = false ] || die "the new vault is approved"
echo "state    the new vault is not approved"
no "Error(Contract, #11)" "sending it 10" call "$SAC" person transfer --from "$(addr person)" --to "$NEW" --amount 100000000
# It needs the admin's authorization, and the admin is now the rules contract, which has no call that gives it.
no "sign auth entries $RULES" "the issuer approves the new vault" call "$SAC" issuer set_authorized --id "$NEW" --authorize true
no "Error(Contract, #3)" "two officers open a case on it, to release it" call "$RULES" one freeze_with_order --officer "$(addr one)" --second "$RUN-two" \
  --holder "$NEW" --reason "$(printf %064d 1)" --order "$(printf %064d 2)" --court false
echo "DONE"
