# SigmaOS-openssh — Current Working & Connection Status

## Component

- **Name:** SigmaOS-openssh
- **Description:** SSH server and client for SigmaOS — secure remote access and file transfer
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/` + `tests/`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- SSH-2 key exchange, userauth (password + publickey), channels, forwarding, SFTP subsystem, `sshd` daemon.

## Contract

- Provides:  `ssh`, `sshd`, `scp`, `sftp`, `sigmaos-openssh`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## Debian-Edition Readiness

- [ ] Ship as a `.deb` via `SigmaOS-pkgs-deb` or a component `build-deb.sh` with
      lintian-clean metadata; provide `ssh.socket`/`sshd.service` units
      compatible with both systemd tracks.
- [ ] Host-key and config layout must honor Debian conventions
      (`/etc/ssh/sshd_config.d/*.conf`, `sshd -t` validation, `sshd_config(5)`
      compatibility) so admin tooling and docs transfer.
- [ ] Include in the Debian live image package list only after e2e-verified;
      remote-install scenarios depend on `openssh-server` reachability.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** key-based auth + SSH-2 protocol implementation
- **Test evidence:** cargo test
- Declared next milestone: key-based auth + SSH-2 protocol implementation
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
