# Third-party materials

The [Apache License 2.0](LICENSE) covers original HellDeck code. Third-party
materials retain their respective terms, including when embedded in the binary.

## Artwork and reference data

- The 111 SVGs in `assets/source/icons/` match files in
  [nvigneux and contributors’ icon collection](https://github.com/nvigneux/Helldivers-2-Stratagems-icons-svg/tree/2fe1d2ceb5397a3b14849afe43a14feb2f21ac58).
  The upstream README invites use in projects. The pinned tree has no separate
  license file. The same artwork appears in the rasterized `assets/atlas.png`
  and deck illustrations. HellDeck grants no independent license to the game
  artwork. Verify permissions before redistributing the artwork.
- The reference table in `assets/source/stratagems.md` comes from
  [HellStrat](https://hellstrat.com/helldivers-2-stratagem-list).
  [Catalog sources](assets/SOURCES.md) and the [coverage audit](assets/WARBOND-AUDIT.md)
  identify the additional community references used to check the input sequences.
  HellDeck makes no claim to the source table's text.
- Helldivers 2 and Elgato Stream Deck names and marks belong to their respective
  owners. HellDeck is an independent community project.

## Rust dependencies

The Linux bundle and source repository include dependency source code and
upstream license notices in [vendor/registry](vendor/registry). Each `.crate`
file is a gzip-compressed tar archive. [Cargo.lock](Cargo.lock) records versions
and checksums. Keep the archives and their notices with redistributed bundles.

The Stream Deck library is available in source form under MPL-2.0. Extract it
from the project root with the following command.

```sh
tar -xzf vendor/registry/elgato-streamdeck-0.14.0.crate
```

The `hidapi` crate includes the C HIDAPI project. Its alternative license terms
and notices are in `etc/hidapi/LICENSE*.txt` inside the crate.
The `unicode-ident` crate also includes Unicode data covered by its
`LICENSE-UNICODE` file.

### Vendored package inventory

This list groups the archives by the license expressions in their Cargo
manifests. Consult the included license files and source headers for details.

| Declared license | Packages and versions |
| --- | --- |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | `unicode-ident-1.0.27` |
| `0BSD OR MIT OR Apache-2.0` | `adler2-2.0.1` |
| `Apache-2.0 OR MIT` | `autocfg-1.5.1`, `equivalent-1.0.3`, `evdev-0.13.2`, `event-listener-5.4.2`, `event-listener-strategy-0.5.4`, `fastrand-2.5.0`, `futures-lite-2.6.1`, `indexmap-2.14.2`, `parking-2.2.1`, `pin-project-lite-0.2.18`, `uuid-1.29.3` |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `linux-raw-sys-0.12.1`, `rustix-1.1.6` |
| `BSD-3-Clause OR Apache-2.0` | `moxcms-0.8.1`, `pxfm-0.1.30` |
| `MIT` | `bitvec-1.1.1`, `bytes-1.12.2`, `cfg_aliases-0.2.2`, `endi-1.1.1`, `font8x8-0.3.1`, `funty-2.0.0`, `hidapi-2.6.7`, `mio-1.2.5`, `nix-0.29.0`, `nix-0.32.0`, `radium-0.7.0`, `simd-adler32-0.3.10`, `slab-0.4.12`, `tap-1.0.1`, `tokio-1.54.1`, `tokio-macros-2.7.2`, `tracing-0.1.44`, `tracing-attributes-0.1.31`, `tracing-core-0.1.36`, `winnow-1.0.5`, `wyz-0.5.1`, `zbus-5.19.0`, `zbus_macros-5.19.0`, `zbus_names-4.3.5`, `zcheapstr-1.4.0`, `zmij-1.0.23`, `zvariant-5.15.1`, `zvariant_derive-5.15.1`, `zvariant_utils-4.2.0` |
| `MIT OR Apache-2.0` | `anyhow-1.0.105`, `arc-swap-1.9.5`, `async-broadcast-0.7.2`, `async-recursion-1.2.0`, `async-trait-0.1.92`, `bitflags-2.13.2`, `cc-1.11.3`, `cfg-if-1.0.5`, `crc32fast-1.5.5`, `crossbeam-queue-0.3.14`, `crossbeam-utils-0.8.23`, `enumflags2-0.7.12`, `enumflags2_derive-0.7.12`, `errno-0.3.15`, `fdeflate-0.3.7`, `find-msvc-tools-0.1.15`, `flate2-1.1.11`, `futures-core-0.3.34`, `futures-io-0.3.34`, `futures-macro-0.3.34`, `futures-task-0.3.34`, `futures-util-0.3.34`, `getrandom-0.4.3`, `hashbrown-0.17.2`, `hex-0.4.3`, `image-0.25.10`, `itoa-1.0.19`, `libc-0.2.191`, `num-traits-0.2.19`, `once_cell-1.21.4`, `ordered-stream-0.2.0`, `pastey-0.2.3`, `pkg-config-0.3.34`, `png-0.18.1`, `proc-macro-crate-3.5.0`, `proc-macro2-1.0.107`, `quote-1.0.47`, `rustversion-1.0.23`, `serde-1.0.229`, `serde_core-1.0.229`, `serde_derive-1.0.229`, `serde_json-1.0.154`, `serde_repr-0.1.21`, `shlex-2.0.1`, `signal-hook-registry-1.4.8`, `socket2-0.6.5`, `syn-2.0.119`, `syn-3.0.10`, `tempfile-3.27.0`, `toml_datetime-1.1.3+spec-1.1.0`, `toml_edit-0.25.20+spec-1.1.0`, `toml_parser-1.1.6+spec-1.1.0` |
| `MIT OR Apache-2.0 OR Zlib` | `zune-core-0.5.3`, `zune-jpeg-0.5.15` |
| `MIT OR Zlib OR Apache-2.0` | `miniz_oxide-0.8.9`, `miniz_oxide-0.9.1` |
| `MIT/Apache-2.0` | `ctrlc-3.5.3`, `fs2-0.4.3` |
| `MPL-2.0` | `elgato-streamdeck-0.14.0` |
| `Unlicense` | `ksni-0.3.7` |
| `Unlicense OR MIT` | `byteorder-lite-0.1.0`, `memchr-2.8.3` |
| `Zlib` | `zlib-rs-0.6.8` |
| `Zlib OR Apache-2.0 OR MIT` | `bytemuck-1.25.2` |
