#!/usr/bin/env bash
# SigmaOS interconnect hook for SigmaOS-openssh.
set -euo pipefail
cmd="${1:-status}"
case "$cmd" in
  status) echo "ssh: $(command -v ssh 2>/dev/null || echo 'sigmaos build pending')" ;;
  info) echo "SigmaOS-openssh — SSH client and server" ;;
  *) echo "usage: tools-sigmaos.sh {status|info}" >&2; exit 2 ;;
esac
