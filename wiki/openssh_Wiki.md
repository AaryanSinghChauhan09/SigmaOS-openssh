# SigmaOS-openssh Component Wiki

SSH server and client for SigmaOS — secure remote access and file transfer

## Overview

SigmaOS-openssh is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `ssh`, `sshd`, `scp`, `sftp`, `sigmaos-openssh`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Component notes

- `openssh`-compatible SSH client and server: SSH-2 protocol, key exchange,
  user authentication (password + public key), encrypted channels, port
  forwarding, SFTP subsystem, and `sshd` daemon.
- Cryptographic abstraction: `Cipher`, `Kex`, `MAC`, `HostKey` traits.
- Session layer: `SshSession` manages key exchange, authentication, and
  multiplexed channels.
- Server: `Sshd` listens on port 22, per-connection handler threads.
- Client: `SshClient` connects, verifies host key, authenticates, opens channels.
- Fail-fast: invalid keys, failed KEX, auth failures rejected immediately.
- Safe concurrency: each connection in its own thread; shared state behind `Arc<Mutex<>>`.
- Secure defaults: password auth disabled, root login disabled, Ed25519/ECDSA host keys.
- CLI: `ssh`, `sshd`, `scp`, `sftp`.
- Logging: sshd → `/var/log/sigmaos/sshd.log`, ssh → `/var/log/sigmaos/ssh.log`.
