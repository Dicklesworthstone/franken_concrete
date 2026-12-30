#!/bin/bash
# Runs the sealer under an account of its own on this Mac, for GATE-SEAL-LIVE-01 (plan §44.7, BD-096).
#
#   bash tools/seal_host.sh --print PROGRAM       shows every command and runs none
#   sudo bash tools/seal_host.sh PROGRAM          runs them; the sealer then serves until Ctrl-C
#
# PROGRAM is fconc-sealer, built for this Mac. A person runs this and not an agent: the account and the key are what
# agents must not reach. It makes the account _fconcseal, which nobody can log in to, and the folder /opt/fconc-seal.
# The key is made here from random bytes, shown nowhere, and kept when this runs again.
#
# It stops if whoever called sudo can become the administrator without a password. Every agent under that account
# could then read the key, and a second account would prove nothing.
#
# To undo it: sudo dscl . -delete /Users/_fconcseal, then delete /opt/fconc-seal.
set -euo pipefail

account=_fconcseal
home=/opt/fconc-seal
clients=staff

show=
if [ "${1:-}" = --print ]; then show=1; shift; fi
if [ $# -ne 1 ]; then echo "usage: seal_host.sh [--print] PROGRAM" >&2; exit 2; fi
program=$1
if [ ! -f "$program" ] || [ "$(basename "$program")" != fconc-sealer ]; then
  echo "$program is not a file named fconc-sealer" >&2; exit 2
fi
if [ "$(uname)" != Darwin ]; then echo "this script knows macOS only" >&2; exit 2; fi

run() { if [ -n "$show" ]; then printf '%q ' "$@"; echo; else "$@"; fi; }

if [ -z "$show" ]; then
  if [ "$(id -u)" -ne 0 ] || [ -z "${SUDO_USER:-}" ] || [ "$SUDO_USER" = root ]; then
    echo "run it with sudo from the account that the agents use" >&2; exit 2
  fi
  if sudo -l -U "$SUDO_USER" | grep -q NOPASSWD; then
    echo "$SUDO_USER becomes the administrator without a password, so an agent can too." >&2
    echo "Take NOPASSWD out of the sudo rules first (sudo visudo, and the files in /etc/sudoers.d)." >&2
    exit 7
  fi
fi

if ! dscl . -read "/Users/$account" UniqueID >/dev/null 2>&1; then
  id=450
  while dscl . -list /Users UniqueID | awk '{print $2}' | grep -qx "$id"; do id=$((id + 1)); done
  if [ "$id" -gt 499 ]; then echo "no free id from 450 to 499" >&2; exit 5; fi
  run dscl . -create "/Users/$account"
  run dscl . -create "/Users/$account" UniqueID "$id"
  run dscl . -create "/Users/$account" PrimaryGroupID 20
  run dscl . -create "/Users/$account" RealName "FrankenConcrete sealer"
  run dscl . -create "/Users/$account" NFSHomeDirectory /var/empty
  run dscl . -create "/Users/$account" UserShell /usr/bin/false
  run dscl . -create "/Users/$account" IsHidden 1
  run dscl . -create "/Users/$account" Password '*'
fi

# The program is the administrator's, the secrets are the sealer's, and clients may only enter the door.
run install -d -o root -g wheel -m 755 "$home" "$home/bin"
run install -o root -g wheel -m 755 "$program" "$home/bin/fconc-sealer"
run install -d -o "$account" -g "$clients" -m 700 "$home/secret"
run install -d -o "$account" -g "$clients" -m 2750 "$home/door"
if [ -n "$show" ] || [ ! -e "$home/secret/sealer.key" ]; then
  run sudo -u "$account" /bin/sh -c "umask 077 && head -c 32 /dev/urandom > $home/secret/sealer.key"
fi

if [ -z "$show" ]; then
  shasum -a 256 "$home/bin/fconc-sealer"
  echo "The sealer serves. In another terminal, as $SUDO_USER, the attacks need:"
  echo "  FCONC_SEAL_SOCKET=$home/door/sealer.sock FCONC_SEAL_SECRET_DIR=$home/secret"
fi
run sudo -u "$account" "$home/bin/fconc-sealer" serve --socket "$home/door/sealer.sock" --secret-dir "$home/secret" \
  --horizon-us 1000000
