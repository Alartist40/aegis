# AEGIS — Technology Articulated for the Faithful

Sovereign, off-grid, offline-first software crafted for communities, families, and individuals seeking technology that respects their values.

**Live site:** https://aegis-d0h.pages.dev

## Ecosystem
- **Mazzaroth** — Off-grid scripture & study vault (JSON • Local • Windows / macOS / Linux).
- **Kerygma** *(in development)* — Offline audio, sermon archive & preaching tools.
- **Leitourgia** *(in development)* — Parish & community offline records and liturgy planner.

## Repository Layout
- `index.html` — Single-file frontend with choreographed scroll-reveal hero (`sun_landscape.png`, `mountain_landscape.png`, `ground_landscape.png`).
- `src/scroll.ts` — Typed source for the lerped scroll choreography.
- `src/main.rs` & `src/sha256.rs` — Optional zero-dependency Rust stdlib server with live SHA-256 checksums for `releases/`.
- `_headers`, `robots.txt`, `sitemap.xml` — Security headers and search-indexing configuration for Cloudflare Pages.

## Local Preview
Open `index.html` directly in a browser, or run the optional Rust server:
```bash
cargo run --release
# http://127.0.0.1:8080
```
