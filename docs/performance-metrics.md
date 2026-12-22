# Performance Metrics

**Last Updated**: 2026-12-22

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 3 086 | 4.5 |
| Tulip | 3 856 | 6.9 |
| Rose | 7 218 | 25.2 |
| Daisy | 13 521 | 13.2 |
| Sunflower | 34 900 | 31.4 |
| Foxglove | 87 225 | 41.7 |
| Giant allium | 152 665 | 35.8 |
| Queen Anne's lace | 115 555 | 69.3 |
| Yarrow | 163 340 | 60.8 |
| Astilbe | 242 038 | 51.1 |
| Rose bush (slowest) | 270 347 | 141.0 |
| Wisteria tree | 289 813 | 62.5 |
| Weeping cherry (most triangles) | 385 468 | 58.4 |
| Cherry tree | 340 808 | 63.4 |

These times are with the release profile (`opt-level = 'z'`). Petal overlap and different petals for each flower make generation slower than before: up to 12 flower variants are generated for each plant.

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
