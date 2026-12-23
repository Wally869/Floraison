# Technical Overview

> This document describes the code after the December 2026 rework. [AUDIT.md](AUDIT.md) has the comparison with the paper and the reasons for the changes.

## Introduction

Floraison implements a procedural flower generation system based on botanical morphology principles. Unlike traditional 3D modeling tools that require manual mesh manipulation, Floraison generates complete flower models from high-level structural and parametric descriptions.

## Motivation

Flowers present unique challenges for 3D modeling:
- Complex hierarchical structures (individual flowers → inflorescences)
- Many similar components arranged in patterns (radial symmetry, phyllotaxis)
- Organic freeform shapes (petals, sepals) that are tedious to model manually
- Botanical constraints that must be respected for realism

The goal is to balance **ease of use** with **botanical accuracy** while maintaining **flexibility** in the types of flowers that can be generated.

## Source Material

This implementation is based on the SIGGRAPH 2005 paper:

**"Floral diagrams and inflorescences: Interactive flower modeling using botanical structural constraints"**
by Takashi Ijiri, Shigeru Owada, Makoto Okabe, Takeo Igarashi

### Key Concepts from Paper

**Floral Diagrams**: Compact 2D representations showing the layout of floral components (pistils, stamens, petals, sepals) on a receptacle. Used by botanists to describe flower structure independent of geometry.

**Inflorescences**: Branching patterns for multiple flowers. Categories include:
- *Indeterminate*: Lower flowers bloom first (raceme, spike, umbel, corymb)
- *Determinate*: Central/top flowers bloom first (dichasium, drepanium)
- *Compound*: Recursive combinations of the above

**Separation of Structure and Geometry**: The paper's core insight—define *what* components exist and *how* they're arranged separately from *what shape* they take.

### Adaptation: Sketch → Parameters

The original paper uses sketch-based interfaces for geometry definition:
- Draw curves to define receptacle profiles
- Draw strokes to deform petal surfaces
- Draw freehand inflorescence axes

Our implementation replaces sketching with **parametric controls**, making the system fully procedural and suitable for algorithmic generation, batch processing, and programmatic control.

## Architecture

### High-Level Data Flow

```
┌─────────────────┐
│  Svelte UI      │  User adjusts parameters
│  (Frontend)     │
└────────┬────────┘
         │ Parameter objects (JSON)
         ↓
┌─────────────────┐
│  WASM Bridge    │  wasm-bindgen bindings
└────────┬────────┘
         │ Rust structs
         ↓
┌─────────────────┐
│  Rust Core      │  Geometry generation
│  - Floral parts │
│  - Assembly     │
│  - Colors       │
└────────┬────────┘
         │ Float32Array (vertices, normals, UVs, colors, indices)
         ↓
┌─────────────────┐
│  Three.js       │  WebGL rendering with vertex colors
│  (Frontend)     │  MeshStandardMaterial (vertexColors: true)
└─────────────────┘
         │ User clicks Export GLB
         ↓
┌─────────────────┐
│  GLTFExporter   │  Three.js → glTF conversion
│  (Three.js)     │
└─────────────────┘
         │ Binary GLB download
         ↓
┌─────────────────┐
│  glTF File      │  Standard 3D format with PBR materials
└─────────────────┘
```

### Rust Module Structure

```
floraison-core/            Geometry with no botany
  skin.rs                  One surface around trunk and limbs
  mesh.rs                  Buffers, from_grid, tube, ellipsoid, instancing
  curve.rs                 Frame, attach, bent_spine, Polyline, bezier, catmull_rom
  bspline.rs               Cubic B-spline surface with precomputed weights
  profile.rs               Receptacle outline by arc length and by area
  reconstruct.rs           2D stroke to 3D curve (paper §6.2)
floraison-components/      One flower
  petal.rs tube.rs receptacle.rs stamen.rs pistil.rs
  stack.rs                 Lays each petal over the inner ones
  inner.rs                 Room for stamens and pistils
  diagram.rs               Whorl to organ transforms (paper §4)
  flower.rs                Assembly, age stages, level of detail
floraison-inflorescence/   Many flowers
  params.rs                Parameters (paper figure 13)
  layout.rs                Structure only: stems, flower sites, leaves
  foliage.rs               Leaves, bracts and leaf stalks
  spacing.rs               Room for each flower, blossom and leaf
  tree.rs                  Trees by space colonization
  assemble.rs              Layout to mesh
floraison-wasm/            generate(json) and default_params()
```

### Frontend Structure

```
floraison-ui/src/lib/
  params.ts                Types and defaults, one to one with the Rust structs
  fields.ts                Label, limits and step of each control
  state.svelte.ts          Plant and viewer state
  presets/                 Species, written with the short notation of build.ts
  components/              Panel, diagram editor, axis sketch
  three/viewer.ts          Scene, light, camera, PNG and GLB output
  three/realistic.ts       Realistic style: garden light and refinement
  three/plantMaterial.ts   Its BSDF for thin plant tissue
  three/tissue.ts          Detail maps of petals and leaves
  three/ground.ts          Moss and soil
  three/organs.ts          Finer mesh for close views
  workers/                 WASM in a worker, latest request wins
  utils/random.ts          Random plants and variation
  utils/rng.ts             Repeatable random numbers
  utils/pointer.ts         Place of the pointer in an element
```

## Conventions

- World +Y is up. A flower faces its local +Y.
- An organ grows along its local +Y. Its adaxial (inner, upper) side is local +Z.
- `attach(azimuth, tilt)`: tilt 0 = along the parent axis, 90° = horizontal, more = drooping.
- Positive curl bends toward the flower axis.
- At the end of a stem, azimuth 90° of the diagram is up. Bilateral flowers need this.
- Parameter colors are sRGB. `MeshData.colors()` returns linear colors.
- Each surface is one sheet. The material must be double-sided.

## Core Systems

### Floral diagram

A whorl radius is a fraction of the receptacle outline, from the apex (0) to the base (1). The outline is measured by arc length, so organs are not compressed on steep parts.

For a region, organ *i* of *n* gets an equal share of the **area** between the inner and outer radius, and the azimuth *i* × 137.5°. This gives the sunflower pattern on a disc, a dome or a cone. When the whorl is indefinite, *n* = area / organ footprint.

### Petals

1. `bent_spine` integrates the curvature along the vein. The length thus does not change with the curl.
2. A net of 11 × 7 control points follows the spine. The outline gives the width, `cup` and `crease` give the cross-section.
3. The cubic B-spline surface is sampled on a grid. Rows are denser at the tip.
4. Ruffles and fringe move the sampled vertices, because their frequency is too high for the control net.

### Petal overlap

`stack.rs` adds the petals from the inside out. Around the flower center, a grid by azimuth and distance keeps the largest angle from the axis so far. A vertex below that angle turns outward around the center, so the petal keeps its length. Neighbor vertices follow smoothly.

The petal bases, the tight heart of a rose, and stamens are not separated. Petals of two different flowers are not compared.

### Inflorescence

`layout.rs` has one builder for all patterns. Racemose patterns differ only in stalk length. Cymes repeat one step with the child to parent ratios. When `sub` is set, each branch end starts a nested builder. `sub_count_top` changes the number of flowers from the first cluster to the last one.

A corymb puts the ends of its stalks evenly on a disc with a radius, a height and a dome. A ring (`RingParams`) is a circle of flowers that does not depend on the pattern. It can have its own flower model. `Blooms` holds all the flower models, so each flower gets the room for its own size.

Each flower site has an age from 0 to 1. Racemose patterns open from the bottom or the edge, cymes from the center.

- **Several flower models**: the age range is split into equal parts, as in the paper.
- **One model**: `FlowerParams::at_stage` interpolates between bud, open and wilted. `color_bud` sets the color of the bud.

Each stalk is integrated from its direction. It leaves along the axis, turns to its down angle, then sags. The sag grows with the length to width ratio, as for a loaded beam, but it is an approximation and not a physical simulation.

`spacing.rs` prevents flowers that go through each other:

1. Each flower is a group of 9 balls on an elastic stalk. Relaxation steps separate the balls from each other, from the stalks of their neighbors and from all branch axes. Then the stalks bend to follow. Above 800 flowers, each flower is one ball.
2. On trees, each blossom and each leaf looks for a free place. If it finds none, it is left out. Thus the counts in the UI are limits.
3. A leaf that goes through a flower or its stalk turns around the stem or bends down (`avoid_flowers`).
4. A wall stands between two flowers that still touch. Petals bend back at the wall. The part near the stalk does not move.

### Irregular growth

Independent random values for each branch cancel out, and the outline stays regular. Thus `trend` in `layout.rs` gives slow changes along and around the axis: neighbors are similar, but one side or one part of the plant is larger, older or more open. Some branches do not develop. The stalks of an umbel start side by side on a small dome.

A leaf has a stalk (petiole) that leaves the stem in an arch and continues below the blade as its main vein. With a length of 0, as for a tulip, the base of the blade lies around the stem (`wrap`) and is not wider than the stem. A compound leaf repeats the blade as leaflets, in pairs along a midrib (`leaflet_fan` 0) or from one point (1). See `foliage.rs`.

A tube can have a lining (`color_inside`) with spots, a star along its lobes and a colored rim.

### Stamens and pistils

`inner.rs` treats each organ as a chain of capsules that can turn around its attachment. Organs that touch turn away from each other. Organs that go through a petal turn back to the inside, or become shorter. In dense discs, such as the sunflower, they become thinner.

### Realistic style

The mesh has a surface kind for each vertex (`Surface` in `mesh.rs`): petal, leaf, stem, bark, pollen or smooth.

- **BSDF** (`plantMaterial.ts`): the surface reflects with GGX and Fresnel. In the sheet, the Kubelka-Munk equations give the light that comes back and the light that goes through, from the thickness and the pigment at each point. Reflected light leaves with a rough diffuse lobe (Oren-Nayar). Transmitted light is part diffuse, part a wide lobe around its direction. The back has less pigment than the front.
- **Detail maps** (`tissue.ts`): slope, thickness and veins of 4 petals and 3 leaves, calculated once on the GPU. Each organ uses one of them with its own pigment, spots and margin.
- **Finer mesh** (`organs.ts`): a smooth surface through the vertex grids, up to 4 times finer in each direction. Plants with many triangles do not change. The stylized view and the GLB file use the original mesh.
- **Shadows** on petals keep some light, as if it had gone through a petal of the same color.
- The values for each surface kind are estimates, not measurements.

While the camera moves, there is one pass for each picture. When it stops, `realistic.ts` averages 96 passes. In each one, the sun is at another point of its disc, one other direction of the sky casts shadows, and the camera is at another point of the lens. It is not path tracing: light that bounces between petals is not calculated.

### Trees

`tree.rs` implements space colonization: Runions, Lane and Prusinkiewicz, *Modeling Trees with a Space Colonization Algorithm*, 2007. It is not in the paper by Ijiri et al.

1. Random attraction points fill the crown outline.
2. Each branch node grows toward the points that are nearest to it. A point goes away when a branch reaches it.
3. Weeping trees get shoots that hang from the branch ends.
4. The branches are smoothed. The radius follows the pipe model: `r = twig × nᵖ` for a branch with *n* twigs, with *p* set by the trunk width.
5. `skin.rs` makes the trunk and the thick limbs. Each limb is a distance field, and a smooth minimum joins them, so a branch leaves the trunk with a collar. Surface nets make one mesh of the result. Thin twigs are tubes with a wide base.
6. Flowers or inflorescences, and leaves, go on the young wood.

Limits: 2 500 flowers, 3 nested levels, 7 cyme levels.

### UI and generator contract

The UI state is the generator input. It must be complete: the generator rejects a parameter that is missing or unknown. To add a parameter:

1. Add it to the Rust struct with its default.
2. Add it to `params.ts`. A test fails if the defaults are different.
3. Add one line to `fields.ts`.

## Tests

- `cargo test --workspace`: geometry, orientation and layout rules from the paper.
- `npm test --prefix floraison-ui`: default parity with Rust, valid meshes for all presets and 150 random plants. It needs a WASM build.
