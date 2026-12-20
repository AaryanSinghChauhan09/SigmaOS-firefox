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

- [SigmaOS-brave](https://github.com/AaryanSinghChauhan09/SigmaOS-brave) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](https://github.com/AaryanSinghChauhan09/SigmaOS-chromium) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-librewolf](https://github.com/AaryanSinghChauhan09/SigmaOS-librewolf) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-waterfox](https://github.com/AaryanSinghChauhan09/SigmaOS-waterfox) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](https://github.com/AaryanSinghChauhan09/SigmaOS-zen-browser) — Zen Browser workspace, theme, and profile integration in Rust
