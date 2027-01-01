# Tokens in a liquidity pool

**The contract's freeze alone does not stop tokens in a liquidity pool from being sold.** It leaves the holder's share
in the pool, where anyone can still buy the tokens with XLM, and the holder can take the share out. The issuer's full
revoke, which the kit sends straight after the freeze, ends this.

Tested on testnet on 1 January 2027 with throwaway keys and test tokens, against a real deployment of the rules
contract. The pool is Stellar's own, between XLM and the token. Both holders joined it before any freeze.

## With one officer's freeze only

The holder had 100 tokens: 50 in their account, and 50 in the pool with 25 XLM.

| Tried | Result |
|---|---|
| The holder puts more into the pool | refused |
| **Another account buys 10 tokens from the pool with XLM** | **allowed** |
| **The holder takes half of their share out** | **allowed: the XLM and the tokens came back to them** |
| The holder sends one token | refused |

The pool held 75 XLM and 150 tokens before the purchase, and about 80.37 XLM and 140 tokens after it. The holder had a
third of the pool, so about 3.3 of their tokens had been sold while they were frozen. The tokens that came back to their
account stayed frozen. The XLM did not: a freeze covers the token, not XLM.

So until the full revoke, somebody willing to buy, a friend of the holder included, can turn the holder's pooled tokens
into XLM that the holder keeps.

## After the issuer's full revoke

Stellar took the holder out of the pool. What was theirs became two claimable balances:

| Tried | Result |
|---|---|
| The holder claims the XLM | allowed |
| The holder claims the tokens while the case is open | refused |
| The holder claims the tokens after the case is released | allowed |

One holder had put all 100 tokens in the pool, so the line in their account was empty. The kit's full revoke also put
0.0000001 of the token on it, and deleting the line was then refused. That matters, because an empty line
[can be deleted and added back](TRUSTLINE_ESCAPE.md) to get around a freeze. Once nobody had a share left, the pool was
gone.

## What an issuer should take from this

- **Finish every freeze with the issuer's key.** The kit's `freeze` does both steps when it has that key. Without it,
  pooled tokens are still for sale. A few seconds pass between the two steps.
- **A release does not put things back.** The holder is not returned to the pool. Their tokens wait in a claimable
  balance until they claim them.
- **Nothing here records what was bought from the pool** while a holder was frozen.

## Not tested

- A pool between the token and another token that is not XLM.
- An issuer that approves new trustlines by hand.
- A pool run by a contract. Such a pool holds the tokens as its own, so a freeze on a person who has a share in it is
  not expected to reach them.

## Run it again

`scripts/testnet-pool.sh` in [casefreeze/kit](https://github.com/casefreeze/kit) sets this up, runs each step and stops
if a result differs from this page.
