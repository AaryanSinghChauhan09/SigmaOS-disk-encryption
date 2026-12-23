# SigmaOS-disk-encryption

Disk encryption management for SigmaOS.

## Features

- **Encryption Ciphers**: AES-XTS, AES-CBC, Twofish, Serpent
- **LUKS/dm-crypt**: Encrypted volume management
- **Key Slots**: Multiple key slots per volume (passphrase/keyfile)
- **Keyfiles**: Auto-unlock keyfile management
- **Auto-Unlock**: Configure automatic volume unlocking
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/disk-encryption.json`

## CLI

```
sigmaos-disk-encryption add-volume <id> <device> <mapper> <cipher> <key-size>
sigmaos-disk-encryption remove-volume <id>
sigmaos-disk-encryption list-volumes
sigmaos-disk-encryption add-keyfile <id> <path> <volume>
sigmaos-disk-encryption list-keyfiles
sigmaos-disk-encryption path
```

## Build & Test

```sh
cargo build
cargo test
```

## See Also

- [SigmaOS-luks](https://github.com/AaryanSinghChauhan09/SigmaOS-luks) — LUKS disk encryption helpers for SigmaOS
- [SigmaOS-systemd-cryptsetup](https://github.com/AaryanSinghChauhan09/SigmaOS-systemd-cryptsetup) — systemd cryptsetup
- [SigmaOS-dm-verity](https://github.com/AaryanSinghChauhan09/SigmaOS-dm-verity) — dm-verity image management
