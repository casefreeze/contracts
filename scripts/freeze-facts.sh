#!/usr/bin/env bash
# What a freeze on Stellar stops and what it leaves alone, tried on testnet with throwaway keys and a
# test token. It is the evidence behind docs/FREEZES.md. No contract of ours is involved: the freeze is
# the asset contract's own `set_authorized`, which is what the case rules call.
#
#   bash scripts/freeze-facts.sh        needs the Stellar CLI, curl and python3, on Linux or WSL
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
export STELLAR_NETWORK=testnet
U=10000000
RUN=ff$(date +%s)$$
die() { echo "STOPPED: $*" >&2; exit 1; }
people="issuer holder friend"
cleanup() { for n in $people; do stellar keys rm "$RUN-$n" --force >/dev/null 2>&1; rm -f "/tmp/$RUN-$n.log"; done; }
trap cleanup EXIT
for n in $people; do stellar keys generate "$RUN-$n" --fund >"/tmp/$RUN-$n.log" 2>&1 & done
wait
addr() { stellar keys address "$RUN-$1"; }
ISSUER=$(addr issuer); HOLDER=$(addr holder); FRIEND=$(addr friend)
ASSET="TEST:$ISSUER"

# tx <command>: setup, retried because the connection to testnet drops now and then.
tx() {
  for _ in 1 2 3 4; do out=$("$@" 2>&1) && return 0; sleep 8; done
  echo "$out" >&2; die "setup"
}
# allowed <what> <command>: must succeed.
allowed() {
  local what=$1; shift
  tx "$@"
  echo "allowed  $what"
}
# refused <reason> <what> <command>: must fail, and for that reason.
refused() {
  local want=$1 what=$2; shift 2
  for _ in 1 2 3 4; do
    out=$("$@" 2>&1) && die "$what was allowed"
    echo "$out" | grep -qF "$want" && { echo "refused  $what ($want)"; return 0; }
    sleep 8
  done
  die "$what failed for another reason: $(echo "$out" | tail -3)"
}
# account <name> <python expression on d>: read from Horizon, only to report what happened.
account() {
  local who=$1 expr=$2 path=${3:-}
  for _ in 1 2 3 4 5; do
    sleep 6
    curl -sf -m 30 "https://horizon-testnet.stellar.org/accounts/$(addr "$who")$path" |
      python3 -c "import sys,json; d=json.load(sys.stdin); print($expr)" 2>/dev/null && return 0
  done
  die "could not read the account of $who"
}
# The holder's line for the test token.
line='next(b for b in d["balances"] if b.get("asset_code")=="TEST")'
offers() { account holder 'len(d["_embedded"]["records"])' /offers; }

pay() { stellar tx new payment --source "$RUN-$1" --destination "$2" --asset "$ASSET" --amount $U; }
pay_xlm() { stellar tx new payment --source "$RUN-holder" --destination "$FRIEND" --amount $U; }
sell() { stellar tx new manage-sell-offer --source "$RUN-holder" --selling "$ASSET" --buying native --amount $U --price 2:1; }
buy() { stellar tx new manage-buy-offer --source "$RUN-friend" --selling native --buying "$ASSET" --amount $((10*U)) --price 1:1; }
claimable() { stellar tx new create-claimable-balance --source "$RUN-holder" --asset "$ASSET" --amount $U --claimant "$FRIEND"; }
drop_line() { stellar tx new change-trust --source "$RUN-holder" --line "$ASSET" --limit 0; }
contract_freeze() { stellar contract invoke --id "$SAC" --source "$RUN-issuer" --send=yes -- set_authorized --id "$HOLDER" --authorize "$1"; }
full_revoke() { stellar tx new set-trustline-flags --source "$RUN-issuer" --trustor "$HOLDER" --asset "$ASSET" --clear-authorize --clear-authorize-to-maintain-liabilities; }
take() { stellar tx new clawback --source "$RUN-issuer" --from "$HOLDER" --asset "$ASSET" --amount $U; }

# The holder has 100 and a standing offer to sell 10 of them, made before any freeze.
tx stellar tx new set-options --source "$RUN-issuer" --set-revocable --set-clawback-enabled
for who in holder friend; do
  tx stellar tx new change-trust --source "$RUN-$who" --line "$ASSET"
  tx pay issuer "$(addr "$who")"
  tx stellar tx new payment --source "$RUN-issuer" --destination "$(addr "$who")" --asset "$ASSET" --amount $((99*U))
done
tx stellar tx new manage-sell-offer --source "$RUN-holder" --selling "$ASSET" --buying native --amount $((10*U)) --price 1:1
tx stellar contract asset deploy --asset "$ASSET" --source "$RUN-issuer"
SAC=$(stellar contract id asset --asset "$ASSET") || die "asset contract"

echo "== after the asset contract's freeze"
tx contract_freeze false
state=$(account holder "'authorized=%s, may keep offers=%s' % (($line)['is_authorized'], ($line)['is_authorized_to_maintain_liabilities'])")
[ "$state" = "authorized=False, may keep offers=True" ] || die "unexpected state: $state"
echo "state    $state"
refused SrcNotAuthorized "the holder sends the token" pay holder "$FRIEND"
refused NotAuthorized "someone sends the token to the holder" pay friend "$HOLDER"
refused NotAuthorized "the issuer sends the token to the holder" pay issuer "$HOLDER"
refused NotAuthorized "the holder offers the token for sale again" sell
refused NotAuthorized "the holder puts the token in a claimable balance" claimable
refused InvalidLimit "the holder deletes the trustline that still has tokens" drop_line
allowed "the holder sends XLM" pay_xlm
[ "$(offers)" = 1 ] || die "the offer made before the freeze is gone"
before=$(account holder "($line)['balance']")
allowed "someone buys from the offer made before the freeze" buy
after=$(account holder "($line)['balance']")
[ "$before -> $after" = "100.0000000 -> 90.0000000" ] || die "unexpected balance: $before -> $after"
echo "         the holder's balance: $before -> $after"

echo "== after the issuer's full revoke"
# Put some on sale again first, to see what the full revoke does to it.
tx contract_freeze true
tx sell
tx contract_freeze false
[ "$(offers)" = 1 ] || die "expected one offer before the full revoke"
allowed "the issuer revokes fully" full_revoke
[ "$(offers)" = 0 ] || die "the offer is still there"
echo "gone     the holder's open offer"
refused SrcNotAuthorized "the holder sends the token" pay holder "$FRIEND"
allowed "the issuer takes tokens back while the holder is frozen" take

echo "== after the freeze is lifted"
tx contract_freeze true
allowed "the holder sends the token" pay holder "$FRIEND"
[ "$(offers)" = 0 ] || die "an offer came back"
echo "not back the offer the revoke removed"
echo "DONE"
