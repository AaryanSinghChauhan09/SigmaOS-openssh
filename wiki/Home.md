# SigmaOS-openssh

SSH server and client for SigmaOS — secure remote access and file transfer

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `ssh`, `sshd`, `scp`, `sftp`, `sigmaos-openssh`
- **Depends on:** none declared
- **Test evidence:** `cargo test`
- **Next milestone:** key-based auth + SSH-2 protocol implementation

## Overview

SSH client and server components for SigmaOS — **protocol-state
scaffold**, not a wire-compatible OpenSSH implementation.

- **Category:** System
- **Language:** Rust
- **Provides:** `ssh`, `sshd`, `scp`, `sftp`, `sigmaos-openssh`

## Current state

The crate models the SSH-2 session lifecycle — `SshSession` tracks
state (`NewKeys` → `Authenticated`), negotiated algorithm enums
(`Cipher`, `KexAlgorithm`, `MacAlgorithm`, `HostKeyAlgorithm`),
channels, and auth results — and ships two binaries:

- `ssh [opts] <user@>host [command]` — `-p` port, `-l` user, `-v`,
  `-N`, `-L` (parsed but **not implemented** in this MVP), `-V`.
  `connect()` opens a real TCP stream, then `kex_exchange()` only sets
  the negotiated-algorithm fields and `authenticate()` auto-succeeds
  when `pubkey_auth` is configured. `exec()` returns a simulated
  `executed: <cmd>` string — **no SSH packets are exchanged**.
- `sshd [opts]` — `-d` debug, `-p` port, `-f` config, `-T` config test,
  `-V`. `Sshd::listen()` accepts TCP connections and tracks sessions.

There are no `scp`/`sftp` binaries (the earlier README's usage examples
were aspirational). Real crypto (AES-CTR/ChaCha20-Poly1305, ECDH,
Ed25519 host keys) and the wire protocol are the next milestones —
see `STATUS.md`/`COMPONENT.toml` for maturity.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: key-based auth + SSH-2 protocol implementation
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-security](https://github.com/AaryanSinghChauhan09/SigmaOS-security) — authentication modules
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-openssh)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
