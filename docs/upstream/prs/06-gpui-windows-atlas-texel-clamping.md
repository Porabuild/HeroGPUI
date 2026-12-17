# 06: gpui_windows: Clamp polychrome sprite sampling to atlas tile centers

Patch: [`06-gpui-windows-atlas-texel-clamping.patch`](06-gpui-windows-atlas-texel-clamping.patch).
Base: `zed@f816e1f`. Patch path: `crates/gpui_windows/src/shaders.hlsl` (+8/-1; moved to `crates/gpui_renderer_d3d11/src/shaders.hlsl` in GPUI `0.3.0`).

`git apply --check`: OK on the `zed@f816e1f` `crates/gpui_windows` source tree.
HLSL shader compilation was **not** run locally (this host is macOS; `shaders.hlsl` is compiled on Windows builds of `gpui_renderer_d3d11`).

Still needed at HeroGPUI's pinned `gpui = "=0.3.0"` (`zed@d68056d`): yes.
`polychrome_sprite_fragment` calls `t_sprite.Sample(s_sprite, input.tile_position)` directly without clamping to the tile's half-texel inset (`gpui_renderer_d3d11-0.3.0/src/shaders.hlsl:1407-1408`).

---

**PR title:** `gpui_windows: Clamp polychrome sprite sampling to atlas tile centers`

**PR body:**

`polychrome_sprite_fragment` samples the Direct3D sprite atlas with `t_sprite.Sample(s_sprite, input.tile_position)` using bilinear filtering. At fractional DPI scaling or non-integer transforms, sample coordinates along a tile edge can straddle the texel boundary and bleed neighboring atlas entries (or transparent gutter pixels) into the rendered image edge.

This clamps `input.tile_position` in `polychrome_sprite_fragment` to the tile's inner texel centers:

```hlsl
float2 atlas_size;
t_sprite.GetDimensions(atlas_size.x, atlas_size.y);
float2 tile_min = (float2(sprite.tile.bounds.origin) + 0.5) / atlas_size;
float2 tile_max = max(
    tile_min,
    (float2(sprite.tile.bounds.origin + sprite.tile.bounds.size) - 0.5) / atlas_size
);
float4 sample = t_sprite.Sample(s_sprite, clamp(input.tile_position, tile_min, tile_max));
```

Taking `max(tile_min, ...)` keeps 1px tiles degenerate-safe (`tile_min == tile_max`) rather than inverting bounds.

Motivation: HeroGPUI and downstream Windows apps (including Poratake) rendering cropped/scaled raster images or multi-sprite UI at 125%/150% DPI scaling without dark/transparent seams around image edges.

Testing: on Windows with `gpui_renderer_d3d11` (`crates/gpui_renderer_d3d11`), build `cargo check -p gpui_renderer_d3d11` (compiles `shaders.hlsl`) and visually inspect polychrome images packed next to distinct neighboring atlas tiles at 125%/150% display scaling.

Release Notes:

- N/A

---

HeroGPUI follow-up once released: remove the corresponding local `shaders.hlsl` workaround in any downstream Windows fork once adopted in published `gpui_renderer_d3d11`.
