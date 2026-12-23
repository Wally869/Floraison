# Performance Metrics

**Last Updated**: 2026-12-23

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 3 086 | 9.9 |
| Tulip | 3 856 | 11.5 |
| Rose | 6 557 | 27.9 |
| Daisy | 13 521 | 54.2 |
| Sunflower | 34 900 | 84.1 |
| Foxglove | 87 225 | 100.2 |
| Giant allium | 152 665 | 48.1 |
| Queen Anne's lace | 115 555 | 88.0 |
| Yarrow | 163 340 | 117.4 |
| Astilbe | 242 038 | 76.1 |
| Rose bush | 202 213 | 140.5 |
| Wisteria tree (slowest) | 318 216 | 277.4 |
| Weeping cherry | 339 004 | 156.4 |
| Jacaranda (most triangles) | 364 180 | 153.5 |
| Cherry tree | 308 642 | 179.5 |

These times are with the release profile (`opt-level = 'z'`). Petal overlap and different petals for each flower make generation slower than before: up to 12 flower variants are generated for each plant. On trees, the wood takes about a third to two thirds of the time.

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
