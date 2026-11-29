# SigmaOS-firefox

Firefox profile and extension manager in Rust for SigmaOS.

## Features

- Firefox profile registry (`profiles.ini` generation)
- Extension validation and manifest tracking
- Typed `user.js` preference generation (`bool`, `int`, `string`)
- Launch argument builder (`-P <profile> -no-remote`)

## Usage

```sh
usage: sigmaos-firefox <command> [args]
commands:
  list                              list profiles
  add <name> <path> [default]       add a profile
  pref <profile> <key> <value>      set a preference (true/false/int/string)
  prefs <profile>                   render user.js for a profile
  ini                               render profiles.ini
  args <profile> [--no-remote]      build launch arguments
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-brave](../SigmaOS-brave/README.md) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](../SigmaOS-chromium/README.md) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-librewolf](../SigmaOS-librewolf/README.md) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-waterfox](../SigmaOS-waterfox/README.md) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](../SigmaOS-zen-browser/README.md) — Zen Browser workspace, theme, and profile integration in Rust
