# Mega da Virada & Lotofácil Generator (Astro + Rust/WASM) 🎲

Aplicação web estática em **Astro + React** alimentada pelo motor estatístico em **Rust compilado para WebAssembly (WASM)**, pronta para hospedagem no **GitHub Pages**.

Suporta **Mega-Sena (Mega da Virada)** e **Lotofácil**, rodando 100% no navegador com as bases históricas oficiais carregadas localmente.

---

## ✨ Funcionalidades

- **Gerador de Jogos (`1` a `500`):** gera combinações únicas com seleção individual de heurísticas ECS e ajuste da tolerância de anti-colisão histórica (bitmask `POPCNT`).
- **Verificador de Jogo:** volante interativo + entrada rápida de texto para conferir se uma combinação já foi sorteada, quantas premiações parciais históricas teria atingido (Quina/Quadra; 11–14 pts) e o diagnóstico em cada heurística.
- **Busca no Histórico:** consulta concursos anteriores por número, trecho de data ou dezenas contidas, com paginação e estatísticas.
- **Desdobramento / Comutação:** selecione `7–24` dezenas na Mega-Sena (ou `16–20` na Lotofácil) — ou use o botão de seleção aleatória — para gerar todas as combinações `C(n, k)`, com filtro opcional pelas heurísticas ativas.
- **Meus Jogos (`localStorage`):** salve, adicione notas, filtre por modalidade, verifique novamente ou remova jogos localmente no navegador.
- **Exportação CSV:** download instantâneo compatível com Excel e Google Sheets (UTF-8 com BOM).

---

## 🏛️ Estrutura do Projeto

- **Raiz (Astro + React + Tailwind):** `src/pages/`, `src/components/`, `src/lib/`, `public/data/`
- **`crates/loteria-core`:** domínio puro, heurísticas ECS, gerador, verificador, busca e combinatória (zero dependências nativas)
- **`crates/loteria-wasm`:** bindings `wasm-bindgen` (`LoteriaEngine`) compilados para `src/wasm/`
- **`crates/loteria-cli`:** CLI, API HTTP (Axum/SQLite) e binário `export-data` (`.xlsx` → JSON)

---

## 🚀 Rodando Localmente

### Pré-requisitos
- Rust + target WebAssembly: `rustup target add wasm32-unknown-unknown`
- `wasm-pack`: `cargo install wasm-pack`
- Node.js 22+

### Passo a passo
```bash
# 1. Instalar dependências do frontend
npm install

# 2. Compilar a biblioteca Rust para WebAssembly
npm run build:wasm

# 3. Iniciar servidor de desenvolvimento Astro
npm run dev
```

### Atualizar dados históricos a partir das planilhas `.xlsx`
Coloque as planilhas atualizadas em `data_dump/` e execute:
```bash
cargo run -p loteria-cli --bin export-data
```
Isso regenera `public/data/mega-sena.json` e `public/data/lotofacil.json`.

### Testes & Build Estático
```bash
# Testes Rust (domínio, heurísticas, gerador, verificador, busca e desdobramento)
cargo test --workspace

# Testes Frontend (localStorage, CSV, parser de dezenas, URLs)
npm test

# Build estático (simulando subpasta do GitHub Pages)
ASTRO_BASE=/mega-da-virada-generator npm run build
npm run preview
```

---

## 🌐 Deploy no GitHub Pages

O repositório já inclui o workflow [.github/workflows/deploy.yml](.github/workflows/deploy.yml):
1. Em **Settings → Pages → Build and deployment**, selecione **GitHub Actions**.
2. Faça push para a branch `main` (ou execute o workflow manualmente via *Actions*).
3. O pipeline compila `loteria-wasm`, executa todos os testes (Rust + Vitest), faz o build estático do Astro com `ASTRO_BASE` automático e publica no GitHub Pages.
