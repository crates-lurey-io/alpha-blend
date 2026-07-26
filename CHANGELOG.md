# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-07-26

Addresses the `alpha-blend` half of [crates-lurey-io/retroglyph#547][rg547]: three different
`/255` rounding conventions across this crate, `gem`, and `retroglyph`, one of which silently
truncated.

[rg547]: https://github.com/crates-lurey-io/retroglyph/issues/547

### Fixed

- **`U8x4Rgba::source_over` no longer truncates.** It used `(v + (v >> 8) + 1) >> 8`, which is
  exactly `floor(v / 255)` for all 65026 reachable inputs, not the round-to-nearest its doc
  comment claimed. Every channel was biased downward by up to a full LSB, so repeated
  compositing drifted darker. It now rounds to nearest, once, from a widened intermediate.
  **Output values change.**
- **`U8x4Rgba::source_over` was wrong for translucent destinations.** It assumed `dst.a == 255`
  and produced incorrect colors otherwise. The general case now costs one division per channel;
  the opaque-destination case still costs none.
- **`SourceOver` alpha is now correct for `f32` too.** 0.2.1 fixed `as * as + ab * (1 - as)` to
  `as + ab * (1 - as)` for the `u8` path only; the `f32` path had the same bug.
- `Plus` saturates at `1.0` instead of returning out-of-range channels.

### Added

- `channel::Channel`: normalized channel arithmetic, implemented for `u8` and `f32`. Blend and
  composite modes are generic over it, so the integer path is exact rather than a detour
  through floats. Not sealed; a downstream `u16` or fixed-point channel gets every mode for
  free.
- Eight more separable blend modes, completing the W3C set of twelve: `Normal`, `Multiply`,
  `Darken`, `Lighten`, `HardLight`, `SoftLight`, `Difference`, `Exclusion`.
- `Composite`, pairing a `BlendMode` with a `CompositeMode`, and `Composite::composite`, which
  returns a premultiplied result without the lossy unpremultiply that `apply` performs.
- `rgba::Premultiplied<T>`, with `PremultipliedU8x4Rgba` and `PremultipliedF32x4Rgba` aliases,
  so a premultiplied pixel cannot be passed where a straight-alpha one is expected.
- `Rgba::<C>::lerp`, generic over the channel type. `U8x4Rgba` now has integer `lerp`, exact at
  both endpoints.
- `F32x4Rgba::is_transparent` / `is_opaque`, matching the `u8` versions.
- `BlendMode::ALL` and `CompositeMode::ALL`.
- `U8x4Rgba::source_over` is now `const fn`.
- The example renders all 25 modes; the README shows them.

### Changed

- **Breaking**: `BlendMode` is renamed `CompositeMode`. The name `BlendMode` now refers to what
  was `blend_modes::SeparableBlendMode`, matching the W3C spec and every comparable library.
  There is no deprecated alias for the old `BlendMode`, because the name is now taken.
- **Breaking**: `RgbaBlend`'s `Channel` associated type becomes a type parameter,
  `RgbaBlend<C: Channel>`. An associated type permits only one channel per implementor, which
  is incompatible with a generic `Composite`.
- **Breaking**: `porter_duff::PorterDuff<C, F>` is removed. Its closure-per-coefficient design
  is `f32`-only and cannot be made generic; `CompositeMode::coefficients` replaces it.
- **Breaking**: `Rgba::premultiply` returns `Premultiplied<Rgba<C>>` rather than `Rgba<C>`, and
  `unpremultiply` moves onto `Premultiplied`. Both are now available for `u8`, not just `f32`.
- **Breaking**: `F32x4Rgba::lerp` is now `Rgba::<C>::lerp` and applies to both channel types.
- `BlendMode` and `CompositeMode` are `#[non_exhaustive]`, so future modes are a minor bump.
- `F32x4Rgba::clamp` is retained but no longer needed after `Plus`.

### Removed

- The internal `vec4` module, which existed only to serve `PorterDuff`, along with its
  size-asserted transmutes.

## [0.2.2] - 2026-07-17

### Added

- `blend_modes` module with `SeparableBlendMode` — W3C Compositing and Blending Level 1
  separable blend modes (`Screen`, `ColorDodge`, `ColorBurn`, `Overlay`), implementing
  `RgbaBlend` alongside the existing Porter-Duff `BlendMode`. Requested by
  crates-lurey-io/retroglyph#112 for `Grid::blit_alpha`.

## [0.2.1] - 2026-06-20

### Fixed

- `U8x4Rgba::source_over` alpha channel now uses the correct Porter-Duff SRC_OVER
  formula: `out_a = src_a + dst_a * (1 - src_a)`. Previously used `a*a` which
  produced values too low for partially-transparent sources (#31).

### Changed

- Replaced `source_over_agrees_with_f32_path` test with `source_over_expected_values`
  comparing against hand-computed standard values (the f32 path has the same bug).

## [0.2.0] - 2026-06-20

### Added

- `U8x4Rgba::from_rgb_u32` / `to_rgb_u32` for u32 packed pixel conversion (#31)
- `U8x4Rgba::source_over` — fast integer SourceOver blend (#31)
- `U8x4Rgba::is_transparent` / `is_opaque` helpers (#31)
- `F32x4Rgba::clamp()` — clamp channels to `[0.0, 1.0]` (#31)
- `F32x4Rgba::premultiply()` / `unpremultiply()` — premultiplied alpha support (#31)
- `F32x4Rgba::lerp()` — linear interpolation between colors (#31)
- Named color constants: `TRANSPARENT`, `BLACK`, `WHITE` on both `U8x4Rgba` and `F32x4Rgba` (#31)
- `Eq + Hash` impls for `U8x4Rgba` (enables `HashMap`/`HashSet` keys) (#31)
- `From<[C;4]>`, `From<(C,C,C,C)>`, and their inverse conversions on `Rgba<C>` (#31)
- `AsRef<[C]>` / `AsMut<[C]>` on `Rgba<C>` (#31)
- `Display` impls for `U8x4Rgba` and `F32x4Rgba` (#31)
- `Default` impl for `BlendMode` (returns `SourceOver`) (#31)
- `Hash` derive on `BlendMode` (#31)
- `Debug`, `Clone`, `Copy` derives on `PorterDuff<C, F>` (#31)
- `PorterDuff::new` is now `pub const` (#31)
- `RgbaBlend::apply_slice` for batch blending with autovectorization potential (#31)
- Size-assert guarded transmutes in `F32x4` ↔ `F32x4Rgba` conversions (#31)
- CI publish workflow (tag-based, OIDC publishing to crates.io) (#31)
- Semver-checks and MSRV targets in Justfile (#31)

### Changed

- **Breaking**: `Rgba<C>` field doc comments are now correct — `r` is Red, `g` is Green,
  `b` is Blue, `a` is Alpha (previously inverted) (#31)
- `BlendMode::apply` now dispatches to `PorterDuff` directly instead of through
  the private `as_rgba_blend_f32` helper (#31)
- Crate-level docs now document the straight-alpha assumption (#31)
- `BlendMode::Plus` docs note that it can produce values > 1.0 (#31)
- `RgbaBlend` trait docs note that only `f32` is currently supported (#31)

### Internal

- Added `rust-version = "1.85"` and expanded rust lint configuration (#31)

## [0.1.2] - 2025-07-19

### Added

- Added an example in `lib.rs`

### Changed

- Tweaked the `## Features` list in `lib.rs`

## [0.1.1] - 2025-07-18

### Changed

- A `!compile_error` if neither `std` or `libm` is enabled

## [0.1.0] - 2025-07-18

### Added

- Initial release
