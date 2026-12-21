# SigmaOS-openssh

SSH server and client for SigmaOS — secure remote access and file transfer.

## Overview

`SigmaOS-openssh` — SSH server and client for SigmaOS — secure remote access and file transfer. It provides an
`openssh`-compatible SSH client and server: SSH-2 protocol, key exchange,
user authentication (password + public key), encrypted channels, port
forwarding, SFTP subsystem, and `sshd` daemon.

It follows the fleet-wide engineering principles: single responsibility,
fail-fast errors, secure defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
- [SigmaOS-pam](https://github.com/AaryanSinghChauhan09/SigmaOS-security) — authentication modules
