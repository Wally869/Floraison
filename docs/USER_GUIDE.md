# Floraison User Guide

Welcome to Floraison, a procedural 3D flower generator based on botanical principles.

---

## Quick Start

1. **Run the application**
   ```bash
   npm run dev
   ```
   Open `http://localhost:5173` in your browser

2. **Select a preset**
   - Open the parameter panel (click hamburger menu on mobile)
   - Choose from the preset dropdown (e.g., "Lily", "Rose", "Daisy")
   - The flower generates automatically

3. **Adjust parameters**
   - Drag the organs in the floral diagram, or open a section and move its sliders
   - The model changes immediately

4. **Export your model**
   - Click **GLB** (3D model) or **PNG** (image) at the top right

---

## Interface

### Preset and plant buttons

- **Preset**: 59 plants. The arrows beside the list and below the plant, or the ← → keys, go to the next one. The camera keeps your angle and zoom. "(modified)" shows when you changed something.
- **Invent a species** (key R): everything is random.
- **Grow a sibling** (key V): small changes, as between two plants of one species. Click again for more change.
- **Undo** (Ctrl+Z) and **Redo** (Ctrl+Y): these include preset changes.
- **Reset**: back to the last preset or random plant.

### Floral diagram

The center is the top of the receptacle. The outer circle is its base. Drag an organ outward or inward to change the radius of its whorl, or around to rotate it.

Each whorl has:

- **Count**
- **Radius**: 0 = top, 1 = base of the receptacle
- **Tilt**: 0° = upright, 90° = horizontal, more = drooping
- **Rotation** and **Scale**
- **Arrangement**: evenly spaced, golden spiral, or a fixed step
- **Fill a region**: spreads the organs between an inner and an outer radius, each with its tilt and scale. Use it for double flowers and disc florets.
- **Indefinite (∞)**: the count is what fits in the region
- **Own shape** (petals and sepals): a shape for this whorl only. Use it for orchids, irises and pansies.

**Irregularity** adds small random differences between organs. **Petal shape** gives each petal its own form.

### Petals and sepals

- **Widest point**: 0 = base, 1 = tip
- **Tip sharpness**: 0 = rounded, 1 = pointed
- **Heart-shaped base**: makes two lobes beside the attachment, as in a lilac leaf.
- **Bud color**: color of the petals in the buds. Without it, buds are a green version of the open flower.
- **Pouch**: makes half of a closed heart. Use two petals in a whorl, as in the bleeding heart.
- **Tip width**: opens the tip. **Notch** and **Fringe** need it.
- **Curl**: + = toward the flower axis (tulip), - = away from it (lily). 1 = half a turn. **Tip curl** acts at the tip only.
- **Cup**: cross-section curve. 1 = closed tube.
- **Crease**: fold along the vein
- **Ruffle waves** and **Ruffle height**
- Colors for the petal, its base, its edge and its vein

### Fused petals (tube)

Bells, trumpets, and the crown of a daffodil. You can use it with free petals.

### Inflorescence

Set the checkbox to put the flower on a plant.

| Pattern | Form | Example |
| --- | --- | --- |
| Solitary | One flower on a stem | Tulip |
| Raceme | Stalked flowers along an axis | Foxglove |
| Spike | Flowers with no stalk | Prairie blazing star |
| Corymb | Flat top, stalks from different heights | Yarrow |
| Umbel | All stalks from one point | Allium |
| Dichasium | Flower with two branches below it, repeated | Clematis |
| Drepanium | Flower with one branch below it, coiled | Forget-me-not |

- **Age**: 0 = all buds, 1 = all open
- **Down angle**: 0° = along the stem, 90° = horizontal
- **Sag**: long and thin stalks bend down from their own weight. **Stem hardness** decreases it.
- **Natural variation**: **Irregularity** changes angles, lengths, bends and the outline, and leaves gaps. **Room between flowers** makes flowers push each other apart.
- **Tropism**: negative = flowers droop, positive = flowers go up
- **Axis sketch**: draw the stem with one stroke, as you see it from the camera. It can also hang down. **Depth of the sketch** makes a spiral from an S, as in the paper.
- **Leaves** and **Bracts**. **Leaf stalk** is the length of the petiole. 0 puts the blade directly on the stem. **Leaflets** makes a compound leaf: the blade then sets the shape of one leaflet. **Leaflet fan** goes from a feather (0) to a hand (1)
- **One-sided** (raceme, spike, corymb): turns the branches toward the front. 0 = all around the stem
- **Radius**, **Height** and **Dome** (corymb): the shape of the flat top. The ends of the stalks are spread evenly on it.

#### Two layers of branches

Set **Second layer: clusters** to put a cluster of flowers on each branch. An umbel of umbels gives Queen Anne's lace. A raceme of racemes gives astilbe. The text at the top shows how many flowers each part has.

| To change | Use |
| --- | --- |
| Number of clusters | **Clusters**, first layer |
| Flowers in each cluster | **Flowers per cluster**, second layer |
| More flowers in the clusters at one end | **Flowers in the top clusters** (umbel: center), first layer |
| Distance of the clusters from the stem | **Cluster stalk** (corymb: **Radius** and **Height of the flat top**), first layer |
| Distance between the flowers of a cluster | **Flower stalk** (corymb: **Radius of the flat top**), second layer |
| Size of a complete cluster | **Cluster size**, first layer |

#### Ring of flowers

Click **+ Add a ring of flowers** for a circle of flowers around the others. It has its own count, distance, height, size and direction. With **Different flower**, it also has its own flower: select **Ring** in the list of flowers to change it. The large outer flowers of the lacecap hydrangea are a ring.

### Flower models by age

With one model, buds are automatic. Click **+** to add a model. Each model gets an equal part of the age range, youngest first.

### Viewer

- **Rotate**: drag. **Zoom**: wheel or pinch. **Pan**: right-click drag or two fingers.
- **Center**: shows the complete model
- **Stylized / Realistic**: rendering style. In the realistic style, light goes through the petals, and the picture becomes better during some seconds after the camera stops. **PNG** always waits for the best quality
- **View**: shadows, wireframe, axes, colors and light. In the realistic style also the garden background and the depth blur (off by default). Drag the sun in the small sky to move the light. Each style has its own sun

---

### Tree

Set the **Tree** checkbox to put the current flower on a tree. If **Inflorescence** is also set, each twig carries the complete inflorescence.

- **Crown**: the outline that the branches fill
- **Seed**: another tree with the same parameters
- **Blossoms**, **Blossom size** and **Blossom direction** (-1 = hang, as wisteria)
- **Branches**: height, bare trunk, number of trunks (more than one makes a shrub), density, gnarl, weeping
- **Tree leaves** and **Fallen petals**

## Export

- **GLB**: glTF 2.0 with positions, normals, UVs, vertex colors and one material
- **PNG**: square image of the current view, 2048 × 2048

The file name is `floraison_[preset]_[time]`.

**Compatible With**:
- Blender (File → Import → glTF)
- Unity (drag and drop)
- Unreal Engine
- Windows 3D Viewer
- Any glTF 2.0 compatible software

---

Petals are single sheets. If one side is not visible in your tool, set the material to double-sided.

---

## Keyboard Shortcuts

- **Escape**: Close mobile panel (when open)

---

## Browser Compatibility

**Fully Supported**:
- Chrome 90+
- Firefox 88+
- Edge 90+
- Safari 14+

**Mobile**:
- iOS Safari 14+
- Android Chrome 90+

**Requirements**:
- WebAssembly support
- WebGL 2.0
- ES2020+ JavaScript

---

## Need Help?

- Check the [Technical Overview](TECHNICAL_OVERVIEW.md) for architecture details
- Review the [Roadmap](ROADMAP.md) for implementation progress
- Open an issue on GitHub for bugs or feature requests
