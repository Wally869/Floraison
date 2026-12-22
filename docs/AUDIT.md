# Audit and paper comparison (December 2026)

Scope: all Rust crates, the UI, and a comparison with `ijiri_siggraph2005_flower.pdf`.

## 1. Divergence from the paper

The code had the vocabulary of the paper, but not its main idea. The paper separates **structure** (floral diagram, inflorescence) from **geometry**. The UI kept only four organ counts from each diagram and rebuilt it with fixed radii and heights.

| Paper | Before | Now |
| --- | --- | --- |
| §4 Floral diagram sets the position of each organ | Reduced to 4 counts by the UI. Whorl radius ignored in Rust | Full diagram, with an interactive editor |
| §4 Diagram mapped to the receptacle in polar coordinates | Position set by a separate height value | Radius is the arc length on the receptacle: 0 = apex, 1 = base |
| §4 "Indefinite" organ regions | Missing. The center of daisy and sunflower was hollow | Equal-area golden spiral. The count comes from the organ size |
| §4 Fused petals | Missing | `tube`: bells, trumpets, crowns |
| §4 Different geometry for each diagram element | One petal shape for the whole flower | Optional shape for each whorl |
| §5.1 Petals are B-spline surfaces with u and v strokes | B-spline, but the tip was always square and the curl changed the length | B-spline with an arc-length spine, cup and crease (u), curl and tip curl (v) |
| §5.1 Sepals | Drawn with the petal mesh and color | Own shape |
| §6.1 Down angle | Measured from the horizontal | Measured from the parent axis |
| §6.1 Internode length, head length, child to parent ratios | Missing | Present |
| §6.1 Tropism, stem hardness, stem width | Missing | Present |
| §6.1 Dichasium | Planar, grew sideways | Two branches per node, each turn rotated |
| §6.1 Drepanium | Was a helix, which is a bostryx | Coils in one plane |
| §6.1 Umbel | One ring at one angle | Fills the cap from center to edge |
| §6.1 Compound inflorescence | Scaled two times, ages ignored | Any pattern in any pattern, 3 levels |
| §6.2 Axis from one 2D stroke, with depth | Code present but not used. Sign rule on the wrong coordinate | Corrected, with a sketch pad in the UI |
| §6.3 Flower models split by age | Missing | `flowers` list, equal split of the age range |
| Bracts | Missing | Present |

### Deliberate differences

- Parameters replace most sketches. This was the design from the start (`TECHNICAL_OVERVIEW.md`).
- With one flower model, buds and wilted flowers come from a continuous morph. The paper gives this as a limitation of its method.
- The umbel has angle and length values for center and edge, not one base length. A dome and a flat umbel need this.
- The corymb calculates its branch lengths from the height of the flat top.
- Leaves and vertex colors are additions.
- Petals have no thickness.

## 2. Defects corrected

- `tip_sharpness` was inverted.
- Tulip petals curled outward.
- Organ `tilt_angle` was ignored for petals and sepals.
- `uv_sphere` had inverted triangles.
- Petals had two coincident layers with a double-sided material. This gave z-fighting and a double file size.
- Umbel flowers were always at the wilted age.
- Astilbe was a bare twig: nested scale factors made its flowers too small to see.
- sRGB vertex colors were used as linear colors, so all colors looked pale.
- Two setters wrote the same sky light color.
- The camera did not frame the model after a preset change.
- `allium-umbel` was not in the preset list of the UI.
- The UI tests looked for a heading that did not exist.

## 3. Duplication removed

| | Before (lines) | After (lines) |
| --- | --- | --- |
| Rust | 13 018 | 3 243 |
| UI, without presets | about 4 800 | about 2 300 |

- Seven pattern files and two compound files are now one layout pass.
- Two flower assembly functions and four copies of the placement loop are now one function.
- Five mesh builders with their own winding code now use `Mesh::from_grid`.
- The parameter panel had about 1 240 lines of repeated sliders. It is now made from `fields.ts`.
- Removed: unused modules (`vector`, `bezier`, `phyllotaxis`), a leftover `src/lib.rs`, and dependencies with no use.

## 4. Efficiency

- B-spline basis weights are calculated once per row and column. Before, a recursive evaluation ran for each vertex, and three times for normals.
- Repeated organs and flowers are generated once, then copied with a transform.
- Detail decreases when a plant has many flowers.
- The worker drops old requests. The 300 ms delay is gone.
- The viewer renders only on change. The transmission material, which needs an extra render pass, is gone.
- The screenshot uses the main renderer, not a second WebGL context.

See `performance-metrics.md` for times.

## 5. Open points

See `known-issues.md`.
