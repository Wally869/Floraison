# Performance Metrics

**Last Updated**: 2026-12-23

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 3 086 | 6.6 |
| Tulip | 3 856 | 7.8 |
| Rose | 6 557 | 29.4 |
| Daisy | 13 521 | 19.4 |
| Sunflower | 34 900 | 37.0 |
| Foxglove | 87 225 | 49.2 |
| Giant allium | 152 665 | 45.7 |
| Queen Anne's lace | 115 555 | 84.7 |
| Yarrow | 163 340 | 118.2 |
| Astilbe | 242 038 | 73.8 |
| Rose bush | 202 213 | 145.2 |
| Wisteria tree (slowest) | 318 216 | 262.8 |
| Weeping cherry | 339 004 | 156.5 |
| Jacaranda (most triangles) | 364 180 | 147.9 |
| Cherry tree | 308 642 | 174.1 |

These times are with the release profile (`opt-level = 'z'`). Petal overlap and different petals for each flower make generation slower than before: up to 12 flower variants are generated for each plant. On trees, about half of the time goes to the skin of the wood, and the rest mostly to the free place for each blossom.

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
