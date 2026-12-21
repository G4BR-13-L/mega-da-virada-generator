# Astro + Rust/WASM Static Site Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Transform the existing Rust lottery library (`mega-da-virada-generator`) into a static Astro + React Islands website powered by Rust compiled to WebAssembly (WASM) for GitHub Pages, supporting both Mega-Sena (Mega da Virada R$ 1 bilhão theme) and Lotofácil.

**Architecture:** Reorganize the repository with Astro at the root and a Cargo workspace under `crates/` (`loteria-core` for pure domain/heuristics/combinatorics, `loteria-wasm` for `wasm-bindgen` browser bindings, and `loteria-cli` preserving the CLI/Axum API plus an `.xlsx -> JSON` exporter). A single static Astro page (`/`) mounts a React `AppShell` with hash-synced tabs (`#gerador`, `#verificador`, `#historico`, `#desdobramento`, `#salvos`) so the WASM module and static JSON histories load once per session.

**Tech Stack:** Rust (Edition 2024), `wasm-bindgen`, `serde-wasm-bindgen`, `wasm-pack`, `getrandom` (`wasm_js`), Astro 5 (`output: 'static'`), React 19, Tailwind CSS v4, TypeScript, Vitest, GitHub Actions (`deploy-pages`).

**Spec:** [docs/superpowers/specs/2026-12-10-astro-wasm-site-design.md](../../specs/2026-12-10-astro-wasm-site-design.md)

## Global Constraints

- Modalities supported: `"mega-sena"` (6 numbers in `1..=60`, 7 heuristics, default collision tolerance `5`) and `"lotofacil"` (15 numbers in `1..=25`, 4 heuristics, default collision tolerance `14`).
- `crates/loteria-core` MUST have zero native-only dependencies (`rusqlite`, `tokio`, `axum`, `calamine` live only in `crates/loteria-cli`); `rayon` is gated behind `#[cfg(not(target_arch = "wasm32"))]`.
- Generator safety cap: `MAX_ATTEMPTS_PER_GAME = 100_000`; `quantidade` bounded to `1..=500`.
- Desdobramento combinatorial caps (enforced in both Rust and UI): Mega-Sena `7..=15` numbers (`<= 5,005` combinations); Lotofácil `16..=20` numbers (`<= 15,504` combinations).
- `localStorage` persistence key: `"loteria_saved_games_v1"` with schema `{ id, modalidade, numeros, origem, nota?, createdAt }`.
- CSV export: UTF-8 with BOM (`\uFEFF`), RFC-4180 escaping, columns `modalidade,jogo,bola_1,...,bola_k,soma,pares,impares,origem,criado_em`.
- GitHub Pages subpath safety: `astro.config.mjs` reads `process.env.ASTRO_BASE ?? '/'` and `process.env.ASTRO_SITE`; all client fetches resolve against `import.meta.env.BASE_URL`.
- Never run `git add -A` or `git add .` — stage only explicit task files so pre-existing workspace files remain untouched.

## Review Focus

1. **Duplicate or out-of-range numbers** passed to `verificar_jogo` or `desdobrar_jogos` (e.g., `[5, 5, 10, 20, 30, 40]` or `[0, 61]`): must return an explicit validation error, never panic on bitshift overflow or silently deduplicate. *(Pinned in Task 2 & Task 5)*
2. **Impossible heuristic configuration** in `gerar_jogos` (e.g., `colisao_historico` with `tolerancia = 1` against non-empty history): must stop at `MAX_ATTEMPTS_PER_GAME` and return partial results + an explanatory `aviso`, never hang the browser tab. *(Pinned in Task 2)*
3. **Corrupted `localStorage` JSON or `QuotaExceededError`** when reading/saving games: must recover cleanly to an empty list on read and return a typed error result (never throw uncaught) on quota overflow. *(Pinned in Task 5)*
4. **CSV notes with commas, quotes, newlines, or accents** (e.g., `Bolão "top", firma`): must start with `\uFEFF` and escape quotes per RFC-4180 without corrupting columns. *(Pinned in Task 5)*
5. **GitHub Pages subpath asset URLs** (`BASE_URL` with or without trailing slash, e.g., `/mega-da-virada-generator` vs `/`): URL builder must produce `/mega-da-virada-generator/data/mega-sena.json` with no double slashes or root-relative 404s. *(Pinned in Task 5 & Task 8)*

---

## File Map

| Area | Files | Responsibility |
| :--- | :--- | :--- |
| Rust Workspace | `Cargo.toml` | Workspace members: `crates/loteria-core`, `crates/loteria-wasm`, `crates/loteria-cli` |
| Core Library | `crates/loteria-core/Cargo.toml`, `src/lib.rs`, `src/model.rs`, `src/heuristics.rs`, `src/generator.rs`, `src/verifier.rs`, `src/search.rs`, `src/combinatorics.rs` | Pure domain structs, bitmasks, ECS heuristics, generator, verifier, historical search, combinatorics |
| WASM Crate | `crates/loteria-wasm/Cargo.toml`, `src/lib.rs` | `#[wasm_bindgen]` `LoteriaEngine` wrapping `loteria-core` |
| CLI & Exporter | `crates/loteria-cli/Cargo.toml`, `src/**`, `src/bin/export_data.rs` | Existing CLI/API/SQLite + `.xlsx -> public/data/*.json` exporter |
| Static Data | `public/data/mega-sena.json`, `public/data/lotofacil.json` | Compact historical draws exported from `data_dump/*.xlsx` |
| Astro & Libs | `package.json`, `astro.config.mjs`, `tsconfig.json`, `vitest.config.ts`, `src/styles/global.css`, `src/lib/types.ts`, `src/lib/engine.ts`, `src/lib/storage.ts`, `src/lib/csv.ts`, `src/lib/parseNumbers.ts` | Static site config, WASM loader, `localStorage`, CSV export, number parser |
| UI Components | `src/layouts/BaseLayout.astro`, `src/pages/index.astro`, `src/components/AppShell.tsx`, `Volante.tsx`, `HeuristicasPanel.tsx`, `GameCard.tsx`, `GeradorTab.tsx`, `VerificadorTab.tsx`, `HistoricoTab.tsx`, `DesdobramentoTab.tsx`, `MeusJogosTab.tsx` | Interactive React Islands for all 5 tools |
| CI/CD & Docs | `.github/workflows/deploy.yml`, `.gitignore`, `README.md` | Automated Rust/WASM + Astro build and GitHub Pages deployment |

---

### Task 1: Cargo Workspace, `crates/loteria-core` (Domain & Heuristics) & `crates/loteria-cli` Migration

**Files:**
- Modify: `Cargo.toml` (convert to Cargo workspace)
- Create: `crates/loteria-core/Cargo.toml`
- Create: `crates/loteria-core/src/lib.rs`
- Create: `crates/loteria-core/src/model.rs`
- Create: `crates/loteria-core/src/heuristics.rs`
- Create: `crates/loteria-cli/Cargo.toml`
- Move/Adapt: existing `src/*` (CLI, Axum API, SQLite infra) into `crates/loteria-cli/src/`

**Interfaces:**
- Produces (`loteria_core`):
  - `pub enum Modalidade { MegaSena, Lotofacil }`
  - `pub struct DrawRecord { pub concurso: u32, pub data: String, pub bolas: Vec<u8> }`
  - `pub struct MegaSena { pub concurso: u32, pub data: String, pub bolas: [u8; 6], pub bitmask: u64 }` with `from_sorted(concurso, data, [u8; 6])`, `from_slice(&[u8]) -> Result<Self, String>`, `soma() -> u16`, `pares() -> u8`, `bitmask() -> u64`, `intersecao(&Self) -> u8`
  - `pub struct Lotofacil { pub concurso: u32, pub data: String, pub bolas: [u8; 15], pub bitmask: u32 }` with matching methods
  - `pub struct HeuristicInfo { pub id: String, pub name: String, pub description: String, pub enabled: bool, pub tolerancia_padrao: Option<u8> }`
  - `pub struct HeuristicConfig { pub id: String, pub enabled: bool, pub tolerancia: Option<u8> }`
  - `pub struct HeuristicPipeline<T>` with `run(&self, jogo: &T) -> bool`, `evaluate(&self, jogo: &T) -> Vec<HeuristicCheck>`
  - `pub fn build_mega_sena_pipeline(historico: &[MegaSena], configs: Option<&[HeuristicConfig]>) -> HeuristicPipeline<MegaSena>`
  - `pub fn build_lotofacil_pipeline(historico: &[Lotofacil], configs: Option<&[HeuristicConfig]>) -> HeuristicPipeline<Lotofacil>`
  - `pub fn mega_sena_heuristic_infos() -> Vec<HeuristicInfo>`
  - `pub fn lotofacil_heuristic_infos() -> Vec<HeuristicInfo>`

- [ ] **Step 1: Create Cargo workspace `Cargo.toml` and `crates/loteria-core/Cargo.toml`**

Workspace `Cargo.toml` lists `members = ["crates/loteria-core", "crates/loteria-cli"]` (we add `loteria-wasm` in Task 4). `loteria-core` depends only on `serde`, `serde_json`, `rand` (with `getrandom` configured for `wasm_js` in target `wasm32`), and `[target.'cfg(not(target_arch = "wasm32"))'.dependencies] rayon = "1.11"`.

- [ ] **Step 2: Write unit tests for `model` and `heuristics` in `crates/loteria-core/src/heuristics.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Lotofacil, MegaSena};

    #[test]
    fn mega_sena_bitmask_and_intersecao() {
        let a = MegaSena::from_slice(&[1, 10, 20, 30, 40, 60]).unwrap();
        let b = MegaSena::from_slice(&[1, 10, 25, 35, 45, 60]).unwrap();
        assert_eq!(a.intersecao(&b), 3);
        assert_eq!(a.soma(), 161);
        assert_eq!(a.pares(), 5);
    }

    #[test]
    fn mega_sena_heuristics_reject_and_accept_boundaries() {
        let hist = vec![MegaSena::from_slice(&[5, 12, 23, 34, 45, 56]).unwrap()];
        let pipe = build_mega_sena_pipeline(&hist, None);
        // Exact collision (6 >= 5) must fail
        assert!(!pipe.run(&hist[0]));
        // 3 consecutive numbers [10, 11, 12, 25, 40, 55] must fail consecutivos
        let consec = MegaSena::from_slice(&[10, 11, 12, 25, 40, 55]).unwrap();
        assert!(!pipe.run(&consec));
        // Valid balanced game with no collision
        let valid = MegaSena::from_slice(&[4, 15, 22, 33, 47, 58]).unwrap();
        assert!(pipe.run(&valid));
    }

    #[test]
    fn lotofacil_heuristics_accept_valid_and_reject_collision() {
        let hist = vec![Lotofacil::from_slice(&[1,2,3,5,7,9,10,12,14,16,18,19,21,23,25]).unwrap()];
        let pipe = build_lotofacil_pipeline(&hist, None);
        assert!(!pipe.run(&hist[0]));
        let valid = Lotofacil::from_slice(&[1,2,4,6,7,9,11,12,14,16,17,19,20,22,24]).unwrap();
        assert!(pipe.run(&valid));
    }
}
```

- [ ] **Step 3: Implement `crates/loteria-core/src/model.rs`, `src/heuristics.rs`, and `src/lib.rs`**

Implement `MegaSena` (validating 6 unique numbers in `1..=60`), `Lotofacil` (15 unique numbers in `1..=25`), `DrawRecord`, `HeuristicPipeline<T>` (with `evaluate(&self, jogo: &T) -> Vec<HeuristicCheck>` returning `{ id, name, passed }` for every heuristic in the pipeline), and all 7 Mega-Sena + 4 Lotofácil heuristics ported cleanly from `src/domain/heuristics.rs` with `#[cfg(not(target_arch = "wasm32"))]` guarding `par_iter()`.

- [ ] **Step 4: Run `loteria-core` tests**

Run: `cargo test -p loteria-core`
Expected: PASS (all tests green).

- [ ] **Step 5: Move existing CLI/API/SQLite code to `crates/loteria-cli/` and verify workspace compiles**

Move `src/bin/`, `src/api*`, `src/application*`, `src/domain*`, `src/infraestructure*`, `src/commands.rs`, `src/shared*`, `src/lib.rs` into `crates/loteria-cli/src/` with `crates/loteria-cli/Cargo.toml` depending on `loteria-core = { path = "../loteria-core" }`, so the root `src/` directory is completely free for Astro.

Run: `cargo check --workspace`
Expected: exits 0 with zero errors.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml crates/loteria-core crates/loteria-cli
git commit -m "refactor: split pure loteria-core crate and move CLI/API to crates/loteria-cli"
```

---

### Task 2: `loteria-core` Generator, Verifier, Search & Combinatorics

**Files:**
- Create: `crates/loteria-core/src/generator.rs`
- Create: `crates/loteria-core/src/verifier.rs`
- Create: `crates/loteria-core/src/search.rs`
- Create: `crates/loteria-core/src/combinatorics.rs`
- Modify: `crates/loteria-core/src/lib.rs`

**Interfaces:**
- Consumes: `MegaSena`, `Lotofacil`, `DrawRecord`, `HeuristicConfig`, `HeuristicPipeline`, `build_mega_sena_pipeline`, `build_lotofacil_pipeline` from Task 1.
- Produces:
  - `pub const MAX_ATTEMPTS_PER_GAME: usize = 100_000;`
  - `pub struct GeneratedGame { pub numeros: Vec<u8>, pub soma: u16, pub pares: u8, pub impares: u8 }`
  - `pub struct GenerationOutput { pub jogos: Vec<GeneratedGame>, pub tentativas_totais: usize, pub aviso: Option<String> }`
  - `pub fn generate_mega_sena(historico: &[MegaSena], quantidade: usize, configs: Option<&[HeuristicConfig]>) -> Result<GenerationOutput, String>`
  - `pub fn generate_lotofacil(historico: &[Lotofacil], quantidade: usize, configs: Option<&[HeuristicConfig]>) -> Result<GenerationOutput, String>`
  - `pub struct PartialHitGroup { pub acertos: u8, pub total: usize, pub concursos: Vec<DrawRecord> }`
  - `pub struct VerificationResult { pub numeros: Vec<u8>, pub soma: u16, pub pares: u8, pub impares: u8, pub ja_sorteado: Option<DrawRecord>, pub acertos_parciais: Vec<PartialHitGroup>, pub heuristicas: Vec<HeuristicCheck> }`
  - `pub fn verify_mega_sena(historico: &[MegaSena], numeros: &[u8], configs: Option<&[HeuristicConfig]>) -> Result<VerificationResult, String>`
  - `pub fn verify_lotofacil(historico: &[Lotofacil], numeros: &[u8], configs: Option<&[HeuristicConfig]>) -> Result<VerificationResult, String>`
  - `pub struct SearchFilter { pub concurso: Option<u32>, pub data: Option<String>, pub dezenas: Vec<u8>, pub page: usize, pub page_size: usize }`
  - `pub struct SearchResult { pub total: usize, pub page: usize, pub page_size: usize, pub items: Vec<DrawRecord> }`
  - `pub fn search_mega_sena(historico: &[MegaSena], filter: &SearchFilter) -> SearchResult`
  - `pub fn search_lotofacil(historico: &[Lotofacil], filter: &SearchFilter) -> SearchResult`
  - `pub struct DesdobramentoOutput { pub total_combinacoes: usize, pub total_aprovadas: usize, pub jogos: Vec<GeneratedGame> }`
  - `pub fn desdobrar_mega_sena(historico: &[MegaSena], numeros: &[u8], filtrar: bool, configs: Option<&[HeuristicConfig]>) -> Result<DesdobramentoOutput, String>`
  - `pub fn desdobrar_lotofacil(historico: &[Lotofacil], numeros: &[u8], filtrar: bool, configs: Option<&[HeuristicConfig]>) -> Result<DesdobramentoOutput, String>`

- [ ] **Step 1: Write failing tests for generator, verifier, search, and combinatorics (including Review Focus #1 and #2)**

Add unit tests covering:
- `generate_mega_sena` returns exact requested count (e.g., 5 unique games), rejects `quantidade == 0` or `> 500`, and when given impossible `colisao_historico` (`tolerancia = 1` with overlapping history) stops at `MAX_ATTEMPTS_PER_GAME` and sets `aviso.is_some()` (Review Focus #2).
- `verify_mega_sena` detects exact match (`ja_sorteado.is_some()`), counts 5-hit (Quina) and 4-hit (Quadra) partial hits, evaluates all 7 heuristics, and returns `Err` on duplicate or out-of-range numbers like `[5, 5, 10, 20, 30, 40]` or `[0, 10, 20, 30, 40, 61]` (Review Focus #1).
- `verify_lotofacil` detects 15-hit exact match and 14/13/12/11 partial hits.
- `search_mega_sena` filters by `concurso`, substring `data`, and `dezenas` subset bitmask, returns descending order by `concurso`, and paginates accurately.
- `desdobrar_mega_sena` generates `C(7, 6) = 7` and `C(8, 6) = 28` unique sorted games, filters when `filtrar = true`, rejects `< 7` or `> 15` numbers, and rejects duplicates/out-of-range (Review Focus #1).
- `desdobrar_lotofacil` generates `C(16, 15) = 16` unique sorted games and rejects `< 16` or `> 20` numbers.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p loteria-core`
Expected: FAIL (modules not implemented yet).

- [ ] **Step 3: Implement `generator.rs`, `verifier.rs`, `search.rs`, and `combinatorics.rs`**

- `generator.rs`: uses `rand::seq::SliceRandom` / `IteratorRandom` to sample `6` of `1..=60` (or `15` of `1..=25`), deduplicates generated games within the batch via `HashSet<u64>`/`HashSet<u32>`, caps total attempts at `quantidade * MAX_ATTEMPTS_PER_GAME`.
- `verifier.rs`: computes bitmask intersection against every draw in `historico`, groups partial hits (`[5, 4]` for Mega-Sena, `[14, 13, 12, 11]` for Lotofácil) sorted by `concurso` descending, and runs `pipeline.evaluate(&jogo)`.
- `search.rs`: iterates `historico` in reverse (`concurso` descending), checks optional `concurso`, case-insensitive substring `data`, and `(draw.bitmask & query_mask) == query_mask`, then slices `[start..end]` for `page` (1-indexed) and `page_size`.
- `combinatorics.rs`: validates unique sorted input within range and count bounds (`7..=15` / `16..=20`), generates lexicographic combinations via iterative index array, optionally filters through `HeuristicPipeline`.

- [ ] **Step 4: Run all `loteria-core` tests**

Run: `cargo test -p loteria-core`
Expected: PASS (all unit tests pass).

- [ ] **Step 5: Commit**

```bash
git add crates/loteria-core/src
git commit -m "feat(core): add generator, verifier, history search, and combinatorics"
```

---

### Task 3: `crates/loteria-cli` Data Exporter (`export-data`) & Static JSON Generation

**Files:**
- Create: `crates/loteria-cli/src/bin/export_data.rs`
- Modify: `crates/loteria-cli/Cargo.toml` (register `[[bin]] name = "export-data"`)
- Create (generated): `public/data/mega-sena.json`
- Create (generated): `public/data/lotofacil.json`

**Interfaces:**
- Consumes: `DrawRecord` from `loteria-core`; `calamine` for reading `data_dump/*.xlsx`.
- Produces: `public/data/mega-sena.json` and `public/data/lotofacil.json` containing JSON arrays of `{ "concurso": u32, "data": String, "bolas": u8[] }` sorted ascending by `concurso` with sorted `bolas`.

- [ ] **Step 1: Write unit test in `export_data.rs` validating row parsing and deduplication**

Test `parse_mega_sena_rows` and `parse_lotofacil_rows` ensuring header rows are skipped, balls are sorted ascending, invalid rows (`bola == 0` or out of range) are skipped, and duplicate `concurso` entries are deduplicated.

- [ ] **Step 2: Implement `crates/loteria-cli/src/bin/export_data.rs`**

Reads `data_dump/mega_sena_asloterias_ate_concurso_*.xlsx` (columns `[0]=concurso, [1]=data, [2..8]=bolas`) and `data_dump/loto_facil_asloterias_ate_concurso_*.xlsx` (columns `[0]=concurso, [1]=data, [2..17]=bolas`), formats Excel serial dates if `Data::DateTime` occurs (`dd/mm/yyyy`), sorts by `concurso` ascending, and writes compact JSON to `public/data/mega-sena.json` and `public/data/lotofacil.json`.

- [ ] **Step 3: Run exporter tests and generate the JSON files**

Run: `cargo test -p loteria-cli --bin export-data && cargo run -p loteria-cli --bin export-data`
Expected: Tests PASS; `public/data/mega-sena.json` (~3,044 records) and `public/data/lotofacil.json` (~3,761 records) created and valid JSON.

- [ ] **Step 4: Commit**

```bash
git add crates/loteria-cli/Cargo.toml crates/loteria-cli/src/bin/export_data.rs public/data/mega-sena.json public/data/lotofacil.json
git commit -m "feat(cli): add export-data binary and export historical JSON datasets"
```

---

### Task 4: `crates/loteria-wasm` WebAssembly Bindings

**Files:**
- Modify: `Cargo.toml` (add `"crates/loteria-wasm"` to workspace members)
- Create: `crates/loteria-wasm/Cargo.toml`
- Create: `crates/loteria-wasm/src/lib.rs`
- Create (generated): `src/wasm/` (output of `wasm-pack build --target web`)

**Interfaces:**
- Consumes: All public APIs of `loteria-core` (Tasks 1–2).
- Produces (JS/TS via `wasm-bindgen` in `src/wasm/loteria_wasm.d.ts`):
  - `class LoteriaEngine`:
    - `constructor(mega_json: string, lf_json: string)`
    - `listar_heuristicas(modalidade: string): JsValue`
    - `estatisticas(modalidade: string): JsValue`
    - `gerar_jogos(modalidade: string, quantidade: number, configs: JsValue): JsValue`
    - `verificar_jogo(modalidade: string, numeros: Uint8Array, configs: JsValue): JsValue`
    - `buscar_historico(modalidade: string, filtro: JsValue): JsValue`
    - `desdobrar_jogos(modalidade: string, numeros: Uint8Array, filtrar: boolean, configs: JsValue): JsValue`

- [ ] **Step 1: Ensure `wasm32-unknown-unknown` target and `wasm-pack` are installed**

Run: `rustup target add wasm32-unknown-unknown && (which wasm-pack || cargo install wasm-pack)`
Expected: Both `wasm32-unknown-unknown` and `wasm-pack` available.

- [ ] **Step 2: Create `crates/loteria-wasm/Cargo.toml` and `crates/loteria-wasm/src/lib.rs`**

Configure `crate-type = ["cdylib", "rlib"]`, dependencies `loteria-core`, `wasm-bindgen = "0.2"`, `serde`, `serde_json`, `serde-wasm-bindgen = "0.6"`, `getrandom = { version = "0.3", features = ["wasm_js"] }`.
Implement `LoteriaEngine` parsing both JSON arrays once in `#[wasm_bindgen(constructor)]` into `Vec<MegaSena>` and `Vec<Lotofacil>`, and delegating all 6 methods cleanly with `Result<JsValue, JsValue>` errors.

- [ ] **Step 3: Build WASM artifact and verify compilation**

Run: `wasm-pack build crates/loteria-wasm --target web --release --out-dir ../../src/wasm`
Expected: Exits 0 and emits `src/wasm/loteria_wasm.js`, `src/wasm/loteria_wasm_bg.wasm`, and `src/wasm/loteria_wasm.d.ts`.

- [ ] **Step 4: Commit**

```bash
git add Cargo.toml crates/loteria-wasm
git commit -m "feat(wasm): add LoteriaEngine wasm-bindgen wrapper"
```
*(Note: `src/wasm/` will be gitignored and generated during `npm run build:wasm` / CI, OR built before `npm run build` — verify `.gitignore` in Task 5.)*

---

### Task 5: Astro + React + Tailwind + Vitest Setup & Tested Client Libraries

**Files:**
- Create: `package.json`, `astro.config.mjs`, `tsconfig.json`, `vitest.config.ts`
- Create: `src/styles/global.css`
- Create: `src/lib/types.ts`
- Create: `src/lib/url.ts`
- Create: `src/lib/parseNumbers.ts`
- Create: `src/lib/csv.ts`
- Create: `src/lib/storage.ts`
- Create: `src/lib/engine.ts`
- Create: `src/lib/__tests__/parseNumbers.test.ts`
- Create: `src/lib/__tests__/csv.test.ts`
- Create: `src/lib/__tests__/storage.test.ts`
- Create: `src/lib/__tests__/url.test.ts`

**Interfaces:**
- Consumes: `LoteriaEngine` from `src/wasm/loteria_wasm.js` (Task 4).
- Produces:
  - `resolveAssetUrl(baseUrl: string, relativePath: string): string`
  - `parseNumbersInput(raw: string, min: number, max: number): { numbers: number[]; invalidTokens: string[]; duplicates: number[] }`
  - `buildCsvContent(games: CsvGameRow[], modality: Modalidade): string` and `downloadCsv(games: CsvGameRow[], modality: Modalidade, filename: string): void`
  - `loadSavedGames(): SavedGame[]`, `saveGames(games: Omit<SavedGame, 'id' | 'createdAt'>[]): { saved: SavedGame[]; error?: string }`, `deleteSavedGame(id: string): SavedGame[]`, `updateSavedGameNote(id: string, nota: string): SavedGame[]`, `clearSavedGames(): void`
  - `initLoteriaEngine(): Promise<LoteriaEngineClient>` (singleton loader with retry support)

- [ ] **Step 1: Initialize `package.json`, `astro.config.mjs`, `tsconfig.json`, `vitest.config.ts`, and install dependencies**

Dependencies: `astro`, `@astrojs/react`, `react`, `react-dom`, `tailwindcss`, `@tailwindcss/vite`, `lucide-react`; devDependencies: `typescript`, `@types/react`, `@types/react-dom`, `vitest`, `jsdom`.
Scripts in `package.json`:
- `"build:wasm": "wasm-pack build crates/loteria-wasm --target web --release --out-dir ../../src/wasm"`
- `"dev": "astro dev"`
- `"build": "astro build"`
- `"preview": "astro preview"`
- `"test": "vitest run"`

`astro.config.mjs` sets `output: 'static'`, `site: process.env.ASTRO_SITE`, `base: process.env.ASTRO_BASE ?? '/'`, integrations `[react()]`, and Vite plugin `@tailwindcss/vite`.

- [ ] **Step 2: Write failing Vitest unit tests (covering Review Focus #1, #3, #4, #5)**

- `url.test.ts`: asserts `resolveAssetUrl('/', 'data/mega-sena.json') === '/data/mega-sena.json'`, `resolveAssetUrl('/mega-da-virada-generator', 'data/mega-sena.json') === '/mega-da-virada-generator/data/mega-sena.json'`, and `resolveAssetUrl('/mega-da-virada-generator/', '/data/mega-sena.json') === '/mega-da-virada-generator/data/mega-sena.json'` (Review Focus #5).
- `parseNumbers.test.ts`: parses `"05, 12 - 23 34; 45 58"`, reports duplicates (`"05 05 12"`) and out-of-range tokens (`"0 61 abc"`) (Review Focus #1).
- `csv.test.ts`: asserts output starts with `\uFEFF`, has exact header `modalidade,jogo,bola_1,bola_2,bola_3,bola_4,bola_5,bola_6,soma,pares,impares,origem,criado_em`, and properly RFC-4180 quotes notes containing commas/quotes/accents (Review Focus #4).
- `storage.test.ts`: tests CRUD under `loteria_saved_games_v1`, deduplication by `(modalidade, sorted numeros)`, graceful recovery when `localStorage` contains `"{broken json"`, and `{ error }` return without throwing on `QuotaExceededError` (Review Focus #3).

- [ ] **Step 3: Run tests to verify they fail**

Run: `npm test`
Expected: FAIL (lib files do not exist yet).

- [ ] **Step 4: Implement `types.ts`, `url.ts`, `parseNumbers.ts`, `csv.ts`, `storage.ts`, `engine.ts`, and `global.css`**

Implement each focused module cleanly matching the Interfaces block above. `engine.ts` uses `init()` from `../wasm/loteria_wasm.js` + `fetch(resolveAssetUrl(import.meta.env.BASE_URL, 'data/mega-sena.json'))` and `lotofacil.json` in parallel, instantiating `LoteriaEngine` once and caching the promise (resetting cache on failure so "Tentar novamente" works).

- [ ] **Step 5: Run Vitest suite**

Run: `npm test`
Expected: PASS (all 4 test files green).

- [ ] **Step 6: Commit**

```bash
git add package.json package-lock.json astro.config.mjs tsconfig.json vitest.config.ts src/styles/global.css src/lib
git commit -m "feat(web): scaffold Astro + React + Tailwind and add tested client libraries"
```

---

### Task 6: Base Layout, `AppShell` & Reusable UI Components (`Volante`, `HeuristicasPanel`, `GameCard`)

**Files:**
- Create: `src/layouts/BaseLayout.astro`
- Create: `src/pages/index.astro`
- Create: `src/components/Volante.tsx`
- Create: `src/components/HeuristicasPanel.tsx`
- Create: `src/components/GameCard.tsx`
- Create: `src/components/AppShell.tsx`

**Interfaces:**
- Consumes: `initLoteriaEngine`, `loadSavedGames`, `Modalidade`, `HeuristicInfo`, `HeuristicConfig`, `SavedGame` from Task 5.
- Produces:
  - `Volante({ maxNumber, selected, maxSelectable, onToggle, accentColor })` — clickable grid `1..60` (10 cols) or `1..25` (5 cols) with accessible `aria-pressed` states.
  - `HeuristicasPanel({ infos, configs, onChange })` — toggle switches for every heuristic + numeric tolerance input (`3..6` Mega-Sena, `11..15` Lotofácil) on the collision heuristic.
  - `GameCard({ modalidade, numeros, soma, pares, impares, onSave, onCopy, isSaved, badge? })` — renders numbered lottery balls + stats + quick actions.
  - `AppShell` — Mega da Virada R$ 1 bilhão hero header, modality switcher (`mega-sena` emerald/gold vs `lotofacil` purple), hash-synced tab bar (`#gerador`, `#verificador`, `#historico`, `#desdobramento`, `#salvos`), WASM loading skeleton + retry error state, shared `savedGames` state and `openInVerifier(numeros)` callback.

- [ ] **Step 1: Create `src/layouts/BaseLayout.astro` and `src/pages/index.astro`**

`BaseLayout.astro` sets Portuguese `<html lang="pt-BR">`, responsive viewport, title `"Mega da Virada R$ 1 Bilhão — Gerador & Analisador Rust/WASM"`, meta description, and imports `../styles/global.css`. `index.astro` mounts `<AppShell client:load />`.

- [ ] **Step 2: Implement `Volante.tsx`, `HeuristicasPanel.tsx`, `GameCard.tsx`, and `AppShell.tsx`**

Build clean, responsive, high-contrast components with Tailwind CSS. `AppShell` initializes the WASM engine via `initLoteriaEngine()`, loads `estatisticas` and `listar_heuristicas` for the active modality, keeps per-modality heuristic config state, and renders placeholder slots for the 5 tabs (wired in Task 7).

- [ ] **Step 3: Verify Astro build compiles cleanly**

Run: `npm run build`
Expected: Exits 0, outputs static site in `dist/`.

- [ ] **Step 4: Commit**

```bash
git add src/layouts src/pages src/components/Volante.tsx src/components/HeuristicasPanel.tsx src/components/GameCard.tsx src/components/AppShell.tsx
git commit -m "feat(ui): add Astro layout, AppShell, Volante, HeuristicasPanel, and GameCard"
```

---

### Task 7: The 5 Interactive Tool Tabs

**Files:**
- Create: `src/components/GeradorTab.tsx`
- Create: `src/components/VerificadorTab.tsx`
- Create: `src/components/HistoricoTab.tsx`
- Create: `src/components/DesdobramentoTab.tsx`
- Create: `src/components/MeusJogosTab.tsx`
- Modify: `src/components/AppShell.tsx` (wire all 5 tabs)

**Interfaces:**
- Consumes: `LoteriaEngineClient`, `Volante`, `HeuristicasPanel`, `GameCard`, `parseNumbersInput`, `downloadCsv`, `saveGames`, `deleteSavedGame`, `updateSavedGameNote`, `clearSavedGames`.
- Produces: Complete user workflows for all 5 tabs described in Spec Section 3.2.

- [ ] **Step 1: Implement `GeradorTab.tsx`**

- Quantity presets (`1, 5, 10, 20, 50`) + numeric input (`1..500`).
- Embeds `HeuristicasPanel`.
- Calls `engine.gerarJogos(modalidade, quantidade, configs)`.
- Displays `aviso` banner if the attempt cap was reached, renders `GameCard` list, and provides batch **"Salvar todos"** and **"Exportar CSV"** buttons.

- [ ] **Step 2: Implement `VerificadorTab.tsx`**

- Embeds `Volante` (`maxSelectable = 6` or `15`) + quick-paste text input parsed via `parseNumbersInput` (showing inline feedback for invalid/duplicate tokens).
- Accepts optional `initialNumbers` prop when jumped to from `MeusJogosTab`.
- Calls `engine.verificarJogo(modalidade, selected, configs)`.
- Displays prominent status banner (Já sorteado com concurso/data vs Inédito), partial-hit summary cards + expandable draw list, heuristic pass/fail checklist, and **"Salvar jogo"** button.

- [ ] **Step 3: Implement `HistoricoTab.tsx`**

- Summary stats strip (`total_concursos`, `ultimo_concurso`, `ultima_data`, `soma_min..soma_max`).
- Filters: concurso number, date substring, and contained numbers input (`parseNumbersInput`).
- Calls `engine.buscarHistorico(modalidade, filter)` with 20 items/page and Prev/Next pagination controls.

- [ ] **Step 4: Implement `DesdobramentoTab.tsx`**

- Embeds `Volante` allowing `7..=15` numbers (Mega-Sena) or `16..=20` numbers (Lotofácil).
- Live combinatorial counter computing `C(n, k)` as the user clicks numbers.
- Toggle **"Filtrar combinações pelas heurísticas ativas"** showing `HeuristicasPanel` when enabled.
- Calls `engine.desdobrarJogos(modalidade, selected, filtrar, configs)`, paginates results (50/page), and offers **"Salvar página"**, **"Salvar todos"** (with quota warning if large), and **"Exportar CSV"**.

- [ ] **Step 5: Implement `MeusJogosTab.tsx` and wire all 5 tabs in `AppShell.tsx`**

- Filter by modality (`todas`, `mega-sena`, `lotofacil`), inline note editing, 1-click **"Verificar"** (switches modality if needed and opens `#verificador` pre-filled), individual delete, clear all (with confirmation), and **"Exportar CSV"**.
- Wire all 5 tab components into `AppShell.tsx`.

- [ ] **Step 6: Run tests and Astro build**

Run: `npm test && npm run build`
Expected: Both PASS with zero TypeScript or build errors.

- [ ] **Step 7: Commit**

```bash
git add src/components
git commit -m "feat(ui): implement generator, verifier, history, combinatorics, and saved games tabs"
```

---

### Task 8: GitHub Pages CI/CD Workflow, `.gitignore`, README & End-to-End Verification

**Files:**
- Create: `.github/workflows/deploy.yml`
- Modify: `.gitignore` (ensure `dist/`, `.astro/`, `node_modules/`, `src/wasm/` are ignored)
- Modify: `README.md` (document local dev, WASM build, data export, and GitHub Pages deployment)

**Interfaces:**
- Consumes: `npm run build:wasm`, `npm test`, `npm run build`, `ASTRO_BASE`, `ASTRO_SITE`.
- Produces: Automated GitHub Pages deployment workflow and verified static bundle in `dist/`.

- [ ] **Step 1: Create `.github/workflows/deploy.yml`**

Triggers on `push` to `main` and `workflow_dispatch`, with `permissions: { contents: read, pages: write, id-token: write }`.
Job `build`:
1. `actions/checkout@v4`
2. `dtolnay/rust-toolchain@stable` with `targets: wasm32-unknown-unknown`
3. `Swatinem/rust-cache@v2`
4. `jetli/wasm-pack-action@v0.4.0`
5. `actions/setup-node@v4` (Node 22, npm cache)
6. `cargo test -p loteria-core`
7. `npm ci`
8. `npm run build:wasm`
9. `npm test`
10. `ASTRO_SITE="https://${{ github.repository_owner }}.github.io" ASTRO_BASE="/${{ github.event.repository.name }}" npm run build`
11. `actions/upload-pages-artifact@v3` (`path: dist`)

Job `deploy`: `actions/deploy-pages@v4`.

- [ ] **Step 2: Update `.gitignore` and `README.md`**

Add `node_modules/`, `dist/`, `.astro/`, `src/wasm/` to `.gitignore`. Update `README.md` with sections for the Astro + WASM static site, local commands (`export-data`, `build:wasm`, `dev`, `test`, `build`), and GitHub Pages setup.

- [ ] **Step 3: Full end-to-end verification (Review Focus #5 subpath check)**

Run:
1. `cargo test --workspace`
2. `npm run build:wasm`
3. `npm test`
4. `ASTRO_BASE=/mega-da-virada-generator npm run build`
5. Verify `dist/index.html`, `dist/data/mega-sena.json`, `dist/data/lotofacil.json`, and `dist/_astro/*.wasm` all exist.

Expected: All commands exit 0 and all expected static artifacts exist in `dist/`.

- [ ] **Step 4: Commit**

```bash
git add .github/workflows/deploy.yml .gitignore README.md
git commit -m "ci: add GitHub Pages workflow and update docs for Astro + WASM site"
```
