# Known Issues

This document tracks known issues and limitations that are not immediately blocking but should be addressed in future iterations.

---

## Petals can intersect

Petals of one flower are laid over each other, but not everywhere: the bases and the tight heart of a double flower can still cross. Flowers of the same plant bend away from each other, but the part near the stalk does not bend, so flowers that are very near can still cross there. Stalks can cross stalks and petals. On trees, a leaf can cross a branch or another leaf. Stamens can cross the bases of petals, and grains in dense discs can touch.

## Petals have no thickness

Each petal is one sheet. It is correct in the viewer and in tools that draw both sides. For a 3D print, add thickness first (in Blender: *Solidify*).

## Bloom order is fixed for each pattern

Racemose patterns open from the bottom or the edge, or from the top with **Top flowers open first**. Other orders, for example from the middle, are not possible.

## Leaves are simple

A compound leaf has one level of leaflets. Leaves that are divided two or three times (astilbe, bugbane, Queen Anne’s lace) use an approximation. Lobed leaves use one too.

---

## Fixed Issues

### Stamen Orientation (Fixed 2025-10-01)

**Status:** FIXED in Epic 8
**Issue:** Stamens were following receptacle surface normal instead of being tiltable from upright to spreading.

**Root Cause:** Orientation logic started with surface normal and applied tilt, rather than starting upright.

**Fix:** Rewrote stamen/pistil orientation in `assembly.rs`:
- Start with upright orientation (pointing along +Y axis)
- Rotate around azimuthal tangent by `tilt_angle`
- 0° = upright (parallel to pistil)
- 90° = spreading horizontally outward

**File:** `floraison-components/src/assembly.rs:231-270`

---

### Pistil Orientation (Fixed 2025-10-01)

**Status:** FIXED in Epic 8
**Issue:** Central pistil oriented perpendicular to receptacle surface instead of pointing straight up.

**Fix:** Added special case for pistils at center (radius ≈ 0) to use identity rotation.

**File:** `floraison-components/src/assembly.rs:212-220`

---

### Corrected in December 2026

- Gap between petals and receptacle
- Inverted `tip_sharpness`
- Vertex colors not shown or too pale
- Curved pistils and stamens not available in the UI

See [AUDIT.md](AUDIT.md) for the full list.
