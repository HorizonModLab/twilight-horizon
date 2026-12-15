![Twilight · HorizonModLab](docs/art/cover.png)

# Twilight Horizon 0.8.4

[Download 0.8.4](https://github.com/HorizonModLab/twilight-horizon/releases/tag/v0.8.4) · [Русский](README.md) · [Report an issue](https://github.com/HorizonModLab/twilight-horizon/issues/new/choose) · [All mods](https://github.com/HorizonModLab/horizon-mods)

**Horizon Stable · 13.12.2026 · `7ec3f5b` · Minecraft 26.3**

If the preferred flower is obstructed, the portal looks for a safe return point elsewhere on the rim. It keeps the diamond when the entire rim is blocked and detects diamonds floating at the surface.

An independent forest dimension with a map and 11 guardian challenges. This patch fixes entity sprite lookup and keeps models visible when individual textures are missing.

## Install on Horizon for Minecraft 26.3

1. Back up your saves and close the game. Download the ZIP from [Releases](https://github.com/HorizonModLab/twilight-horizon/releases). Extract the ZIP and keep `twilight_horizon.hmod` intact.
2. Place the single `.hmod` in the instance's `horizon-native-mods` directory beside `options.txt`. Remove older copies first. Install the same build on clients and server.
3. Review the native code before allowing the launcher to compile it. Enable the mod in Horizon Launcher. Start with a new test world.

## First steps

Dig a 2×2 pool one block deep. Fill it with four water sources. Plant flowers on all twelve surrounding blocks, including the corners. Throw a diamond into the pool, wait for the flash and step in.

Use `/twilight progress` for nearby goals, `/twilight map` for the map and `/twilight home` to return. Bring all players home before disabling the mod. Existing Java worlds and progression are not imported.

Inspired by [The Twilight Forest](https://github.com/TeamTwilight/twilightforest). The world layout, models and campaign are independent. See [coverage](PARITY.md) for differences.

## Build and verification

Use Rust with the 2024 edition, Python 3.11 or newer and `cargo-horizon-mod`. Follow the resource preparation steps above, if applicable. Checked-in assets can be used as supplied.

```sh
cargo horizon-mod check
cargo fmt --check
cargo test --lib --features horizon-mod-api/testing
cargo clippy --all-targets --features horizon-mod-api/testing -- -D warnings
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/twilight_horizon.hmod
python3 scripts/bundle.py
```

Select **Stable** in Horizon Launcher. The build identifier is `nightly-2026-12-13-7ec3f5b`. This version targets the official SDK for `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` and Rust 1.99.1. Windows gameplay and dedicated server testing are pending.
