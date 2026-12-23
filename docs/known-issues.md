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

See [AUDIT.md](AUDIT.md) for the issues that are corrected.
