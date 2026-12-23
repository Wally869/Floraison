# Floraison

**Procedural 3D flower generation based on botanical principles**

Floraison is a web-based tool for generating botanically accurate 3D flowers using pure algorithmic approaches. Based on the SIGGRAPH 2005 paper by Ijiri et al., it uses floral diagrams and inflorescence patterns to create diverse flower models without manual editing.

## 🌸 [Try it Live](https://wally869.github.io/Floraison/)

## Gallery

<p align="center">
  <img src="media/gallery.jpg" width="100%" alt="The 59 presets" />
</p>

## Features

- **59 plants**: single flowers, composite heads, bells, bilateral flowers, inflorescences, trees and shrubs
- **Floral diagrams**: interactive editor for the whorls of petals, sepals, stamens and pistils
- **Inflorescences**: raceme, spike, corymb, umbel, dichasium and drepanium, which can be nested
- **Trees and shrubs**: branches grow by space colonization (Runions et al. 2007) and can carry any flower
- **Natural variation**: petals lie over each other, stalks sag, and flowers make room for their neighbors
- **Invent a species / Grow a sibling**: random plants, or other individuals of the same species
- **Two rendering styles**: stylized, or realistic with light through the petals, soft shadows and depth of field
- **Purely procedural**: all geometry comes from parameters
- **High-performance compute**: Rust core compiled to WebAssembly
- **Interactive preview**: Real-time 3D visualization with Three.js
- **glTF export**: Industry-standard format for use in other tools

## Tech Stack

- **Compute**: Rust → WebAssembly (wasm-bindgen)
- **Frontend**: SvelteKit + TailwindCSS
- **Rendering**: Three.js
- **Export**: glTF 2.0

## Project Status

🚧 In active development for the [Made with Claude](https://build.anthropic.com) contest

## Getting Started

### Prerequisites

- **Rust** (latest stable): [rustup.rs](https://rustup.rs)
- **Node.js** 20.19+ and npm 9+: [nodejs.org](https://nodejs.org)
- **wasm-pack**: `cargo install wasm-pack`
- **cargo-watch** (optional, for auto-rebuild): `cargo install cargo-watch`

### Quick Start

```bash
# Clone the repository
git clone https://github.com/Wally869/Floraison
cd Floraison

# Install dependencies
npm run setup

# Start development server (auto-rebuilds WASM + hot-reload UI)
npm run dev

# Open browser to http://localhost:5173
```

### Available Commands

**Development:**
```bash
npm run dev              # Start dev servers (WASM + UI with hot reload)
npm run dev:wasm         # Watch Rust files and rebuild WASM
npm run dev:ui           # Start UI dev server only
```

**Building:**
```bash
npm run build            # Production build (optimized WASM + UI)
npm run build:wasm       # Build WASM only
npm run build:ui         # Build UI only
```

**Testing:**
```bash
npm run test             # Run all tests (Rust + UI)
npm run test:rust        # Rust tests only
npm run test:ui          # UI tests only
```

**Code Quality:**
```bash
npm run check            # Type check all code
npm run format           # Format code (rustfmt + prettier)
npm run lint             # Lint code (clippy + eslint)
```

**Maintenance:**
```bash
npm run clean            # Remove build artifacts
```

### Project Structure

```
floraison/
├── floraison-core/          # Core math & geometry (Rust)
├── floraison-components/    # Flower component generators (Rust)
├── floraison-inflorescence/ # Branching patterns and plant assembly (Rust)
├── floraison-wasm/          # WASM bindings (Rust)
├── floraison-ui/            # Web UI (SvelteKit + TailwindCSS)
│   └── src/lib/wasm/        # Generated WASM output
├── docs/                    # Documentation
├── package.json             # Root npm scripts
└── Cargo.toml              # Rust workspace

```

### Development Workflow

1. **Make changes** to Rust code in `floraison-*/src/`
2. **WASM auto-rebuilds** (if `npm run dev` is running)
3. **UI hot-reloads** automatically in browser
4. **Test changes** with `npm run test`
5. **Format code** with `npm run format` before committing

## Documentation

- [User Guide](docs/USER_GUIDE.md) - Complete user manual with parameter reference and tips
- [Audit and paper comparison](docs/AUDIT.md) - What follows the paper, and what does not
- [Technical Overview](docs/TECHNICAL_OVERVIEW.md) - Architecture and implementation details
- [Implementation Roadmap](docs/ROADMAP.md) - Original development plan (historical)

## Reference

Based on: *Floral diagrams and inflorescences: Interactive flower modeling using botanical structural constraints*
Ijiri, Owada, Okabe, Igarashi (SIGGRAPH 2005)

## License

MIT
