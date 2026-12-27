# tv-render-engine

Rust text layout for immediate-mode renderers. No dependencies beyond `std`.
The caller splits text into same-face runs, owns the fonts and textures, and
supplies measurement, ascent and drawing callbacks. No rasterizer or font data
is included.

```rust
use tv_render_engine::{draw_runs, measure_runs};

let runs = ["A", "→"];
let metrics = |run: &str| if run == "A" { (8, 12) } else { (10, 16) };
let size = measure_runs(runs, |run| Some(metrics(run)));
let mut positions = Vec::new();
let drawn = draw_runs(&mut positions, &runs, (10, 20), 9,
    |_, run| Some(if run == "A" { 9 } else { 12 }),
    |out, run, x, y| { out.push((x, y)); metrics(run) });
assert_eq!(positions, [(10, 20), (18, 17)]);
assert_eq!(drawn, size);
```

`draw_runs` uses the primary ascent when positive, otherwise the largest
available ascent. It reports advance and maximum run height, not ink bounds.
Use pixel coordinates and metrics whose intermediate sums fit `i32`.
Normalize user input with `text_scale` before calling `scaled_px` with the
largest font size to scale. Pair `measure_key` with the font size and face
for approximate caches only. At frame end `evict_stale` releases unused
textures only above a soft limit; it never removes this frame's entries.

## Build and test

```sh
cargo build --locked --offline
cargo test --locked --offline
cargo package --locked --offline
```

Use the crate through Cargo or vendor `src/engine.rs` with `LICENSE`.
MIT © 2026 meneerkrabs.
