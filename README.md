# SRTG Horizon

Port of [Sprez's Realistic Terrain Generator (SRTG)](https://github.com/sprezmods/sprezs-realistic-terrain-generator) to the [Horizon](https://horizon-launcher.com) platform (Minecraft in Rust).

## Status: INCOMPLETE / ABANDONED

This mod is **not finished**. Development stopped due to lack of motivation. The terrain generation works but has several known limitations (see below). Anyone is free to take this code and continue working on it. **Please give credit to the original author (see Credits).**

## What Works

- Generates SRTG terrain in a custom dimension (`srtg_horizon:srtg`)
- Terrain includes: mountains, valleys, rivers, lakes, cliffs, beaches, islands, and partial-block (1/8) smoothing on gentle slopes
- Custom dimension accessible via `/execute in srtg_horizon:srtg run tp @s 0 100 0`
- Uses SRTG Rust crates directly (terrain-core, mc-export, mc-native) via crates.io
- SRTG custom blocks are mapped to vanilla equivalents (layer blocks → grass_block, dirt, etc.)
- Performance optimizations: nearest continent only, erosion steps reduced to 60

## Known Limitations

- **No custom blocks**: SRTG's custom blocks (layer blocks, plants, trees) are mapped to vanilla equivalents or skipped. A content mod is needed to register them properly.
- **No custom biomes**: The dimension uses a fixed biome source (`minecraft:plains`). SRTG has its own biomes but they are not mapped to Horizon biome sources.
- **Slow loading**: Terrain generation is heavy on weak hardware (Celeron, 2 cores). Initial world load can take 30-60 seconds.
- **Abrupt continent boundaries**: The "nearest continent only" optimization skips seam easing between continents, causing visible seams at boundaries.
- **No structures**: SRTG structures (villages, etc.) are not generated.
- **No caves**: Cave generation from SRTG is not mapped.
- **No trees/plants**: SRTG's custom trees and plants are skipped (need content mod).
- **Height reduced**: World height is 384 (min_y -64) instead of SRTG's default 768.

## Build Instructions

### Prerequisites
- Rust (latest stable)
- `cargo-horizon-mod` CLI
- Horizon launcher with a modded instance

### Build
```bash
cd srtg-horizon
cargo horizon-mod build
```

The `.hmod` file will be in `target/horizon-mod/srtg_horizon.hmod`.

### Install
Copy the `.hmod` to your Horizon instance's native mods folder:
```
~/.local/share/horizon/instances/<instance>/horizon-native-mods/
```

Add to `horizon-mods.txt`:
```
mod.srtg_horizon:true
```

## Dependencies

- `mc-native` v0.1.8 (crates.io) — SRTG terrain generator core
- `mc-export` v0.1.0 (crates.io) — SRTG block export
- `terrain-core` v0.1.3 (crates.io) — SRTG terrain simulation
- `horizon-mod-api` — Horizon mod API (from SDK)

## Credits

- **Original SRTG mod**: Sprez (https://github.com/sprezmods/sprezs-realistic-terrain-generator) — LGPL-3.0
- **Horizon port**: Fernando (user) — this project
- **AI assistance**: Codebuff (https://codebuff.com)

## License

This mod follows SRTG's LGPL-3.0 license. The original SRTG code remains under LGPL-3.0. Modifications and the Horizon integration code are also under LGPL-3.0.

## Files

- `src/lib.rs` — Main mod code: ChunkGenerator implementation, block mapping, dimension registration
- `Cargo.toml` — Dependencies and build config
- `horizon-mod.toml` — Horizon mod metadata