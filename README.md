# SigmaOS-firefox

Firefox profile and extension manager in Rust for SigmaOS.

## Features

- Firefox profile registry (`profiles.ini` generation)
- Extension validation and manifest tracking
- Typed `user.js` preference generation (`bool`, `int`, `string`)
- Launch argument builder (`-P <profile> -no-remote`)

## Usage

```bash
cargo run -- profiles-ini
cargo test
```

## License

GPL-3.0-or-later
