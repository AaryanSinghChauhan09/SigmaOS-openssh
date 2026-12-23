# AGENTS.md — SigmaOS-openssh

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; feature branches only for work needing tests.
- Tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Repository Skill

- Read `.agents/skills/sigmaos-openssh-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).

## Component notes

- `openssh`-compatible SSH client and server: SSH-2 protocol, key exchange,
  user authentication (password + public key), encrypted channels, port
  forwarding, SFTP subsystem, and `sshd` daemon.
- Cryptographic abstraction: `Cipher`, `Kex`, `MAC`, `HostKey` traits with
  concrete implementations for AES-CTR, ChaCha20-Poly1305, SHA2, ECDSA,
  Ed25519.
- Session layer: `SshSession` manages key exchange, authentication, and
  multiplexed channels over a single TCP connection.
- Server: `Sshd` listens on port 22, accepts connections, spawns per-connection
  handler goroutines (threads), enforces `MaxStartups`, `LoginGraceTime`.
- Client: `SshClient` connects to remote host, verifies host key, authenticates,
  opens session/sftp/forward channels.
- Fail-fast: invalid keys, failed KEX, auth failures rejected immediately.
- Safe concurrency: each SSH connection handled in its own thread; shared
  state protected by `Arc<Mutex<>>` or lock-free structures.
- Logging: all operations logged to `/var/log/sigmaos/sshd.log` and
  `/var/log/sigmaos/ssh.log`.
- CLI: `ssh <host> [command]`, `sshd [-d] [-p <port>]`, `scp`, `sftp`.
- Secure defaults: password auth disabled by default, root login disabled,
  only Ed25519/ECDSA host keys, no empty passwords.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
