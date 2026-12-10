# Especificação de Design: Site Estático Astro + Rust/WASM (Mega da Virada & Lotofácil)

**Data:** 2026-12-10
**Status:** Rascunho para revisão

---

## 1. Objetivo e Escopo

Transformar a biblioteca Rust existente (`mega-da-virada-generator`) em um site estático construído com **Astro** e **React Islands**, hospedado no **GitHub Pages**, com o motor de domínio e heurísticas compilado em **WebAssembly (WASM)** a partir do código Rust.

O site suporta as duas modalidades já existentes no repositório:
- **Mega-Sena** (com identidade visual voltada à Mega da Virada de R$ 1 bilhão — 6 dezenas entre 1 e 60).
- **Lotofácil** (15 dezenas entre 1 e 25).

### Funcionalidades obrigatórias
1. **Gerador de jogos (`1` a `N` jogos):** geração com seleção individual de heurísticas e ajuste de tolerância de colisão.
2. **Verificador de jogo:** informar um jogo e verificar instantaneamente se já foi sorteado no passado, quais premiações parciais históricas teria atingido e quais heurísticas aprova ou reprova.
3. **Busca no histórico:** consultar concursos anteriores por número, data ou dezenas contidas.
4. **Desdobramento / comutação:** informar 7+ dezenas na Mega-Sena (ou 16+ na Lotofácil) e gerar todas as combinações matemáticas `C(n, k)`, com opção de filtrar pelas heurísticas ativas.
5. **Exportação CSV:** download client-side em formato compatível com Excel e Google Sheets (UTF-8 com BOM).
6. **Jogos salvos (`localStorage`):** salvar, listar, filtrar, conferir e remover jogos localmente no navegador.
7. **Deploy no GitHub Pages:** build automatizado (Rust → WASM + Astro estático) via GitHub Actions.

---

## 2. Arquitetura do Repositório e Crates

O projeto Astro fica na **raiz do repositório**, e o código Rust é organizado como Cargo Workspace em `crates/`:

```text
/
├── astro.config.mjs                 # output: 'static', React + Tailwind, base configurável
├── package.json                     # Astro, React, Tailwind CSS, Vitest
├── Cargo.toml                       # Workspace Rust (crates/loteria-core, loteria-wasm, loteria-cli)
├── crates/
│   ├── loteria-core/                # Domínio puro, heurísticas ECS, gerador, verificador, busca e desdobramento
│   ├── loteria-wasm/                # Bindings wasm-bindgen (alvo wasm32-unknown-unknown)
│   └── loteria-cli/                 # CLI, API HTTP (Axum), SQLite/migrations e exportador .xlsx -> JSON
├── data_dump/                       # Planilhas históricas originais (.xlsx)
├── public/data/
│   ├── mega-sena.json               # Histórico compacto exportado (~3.044 concursos)
│   └── lotofacil.json               # Histórico compacto exportado (~3.761 concursos)
├── src/
│   ├── layouts/BaseLayout.astro     # HTML base, metadados SEO, fontes e tema
│   ├── pages/index.astro            # Página única estática montando o shell interativo
│   ├── components/                  # Ilhas React (AppShell, Gerador, Verificador, Historico, Desdobramento, MeusJogos, Volante, HeuristicasPanel)
│   ├── lib/                         # Wrapper TS do WASM, store localStorage, exportador CSV, parser de dezenas
│   └── wasm/                        # Saída do wasm-pack (--target web)
└── .github/workflows/deploy.yml     # CI/CD: Rust/WASM + Astro -> GitHub Pages
```

### 2.1 `crates/loteria-core`
- Contém as entidades `MegaSena` e `Lotofacil` **sem dependências nativas** (`rusqlite`, `tokio`, `axum` ficam exclusivamente em `loteria-cli`).
- O módulo `heuristics` preserva todas as heurísticas ECS atuais:
  - **Mega-Sena (7 heurísticas):** `soma_range`, `paridade`, `distribuicao_dezenas`, `consecutivos`, `range_minimo`, `balanceamento_baixo_alto`, `colisao_historico` (tolerância padrão `5`).
  - **Lotofácil (4 heurísticas):** `lf_soma_range`, `lf_paridade`, `lf_consecutivos`, `lf_colisao_historico` (tolerância padrão `14`).
- `ColisaoHistorico` usa iteração paralela com `rayon` apenas quando `#[cfg(not(target_arch = "wasm32"))]` e iteração sequencial de bitmasks `u64`/`u32` em WASM.
- Novos módulos puros em `loteria-core`:
  - `generator`: geração de `N` jogos com teto de segurança (`max_attempts_per_game = 100_000`), evitando loops infinitos quando heurísticas forem restritivas demais; usa `rand` com feature `getrandom` compatível com `wasm_js`.
  - `verifier`: verifica um jogo contra todo o histórico usando bitmasks (`POPCNT`), retornando:
    - `ja_sorteado: Option<ConcursoMatch>` (6 acertos na Mega-Sena / 15 na Lotofácil);
    - `acertos_parciais`: contagem e lista de concursos com 5 e 4 acertos (Mega-Sena) ou 14, 13, 12 e 11 acertos (Lotofácil);
    - `avaliacao_heuristicas`: lista `{ id, name, passed }` para cada heurística da modalidade.
  - `search`: filtra o histórico por número exato de concurso, texto de data ou subconjunto de dezenas contidas (via bitmask `(draw_mask & query_mask) == query_mask`), retornando resultados paginados ordenados do concurso mais recente para o mais antigo.
  - `combinatorics`: gera combinações `C(n, k)` em ordem lexicográfica para `k = 6` (Mega-Sena, `7 <= n <= 15`, máximo `5.005` combinações) e `k = 15` (Lotofácil, `16 <= n <= 20`, máximo `15.504` combinações), com filtro opcional pelo `HeuristicPipeline`.

### 2.2 `crates/loteria-wasm`
Expõe uma struct `LoteriaEngine` via `#[wasm_bindgen]` para carregar o histórico uma única vez em memória e evitar re-serialização a cada interação:

| Método WASM | Entrada | Saída (via `serde-wasm-bindgen`) |
| :--- | :--- | :--- |
| `new(mega_json, lf_json)` | Strings JSON dos dois históricos | Instância `LoteriaEngine` com bitmasks pré-calculadas |
| `listar_heuristicas(modalidade)` | `"mega-sena" \| "lotofacil"` | `HeuristicInfo[]` (inclui `tolerancia_padrao`) |
| `estatisticas(modalidade)` | `"mega-sena" \| "lotofacil"` | `{ total_concursos, ultimo_concurso, ultima_data, soma_min, soma_max }` |
| `gerar_jogos(modalidade, quantidade, configs)` | `quantidade: 1..=500`, `HeuristicConfig[]` | `{ jogos: GeneratedGame[], tentativas_totais, aviso?: string }` |
| `verificar_jogo(modalidade, numeros, configs)` | `numeros: u8[]`, `HeuristicConfig[]` | `VerificationResult` (exato, parciais, diagnóstico de heurísticas) |
| `buscar_historico(modalidade, filtro)` | `{ concurso?, data?, dezenas?, page, page_size }` | `{ total, page, page_size, items: DrawRecord[] }` |
| `desdobrar_jogos(modalidade, numeros, filtrar, configs)` | `numeros: u8[]`, `filtrar: bool`, `HeuristicConfig[]` | `{ total_combinacoes, total_aprovadas, jogos: GeneratedGame[] }` |

### 2.3 Pipeline de Dados (`crates/loteria-cli`)
- Mantém os binários existentes `cli` e `api` usando `loteria-core`.
- Adiciona binário `export-data` que lê `data_dump/mega_sena_asloterias_ate_concurso_*.xlsx` e `data_dump/loto_facil_asloterias_ate_concurso_*.xlsx` (via `calamine`) e gera:
  - `public/data/mega-sena.json`
  - `public/data/lotofacil.json`
- Formato compacto de cada registro:
  ```json
  { "concurso": 3044, "data": "10/12/2026", "bolas": [4, 12, 23, 38, 49, 57] }
  ```
- Os arquivos JSON gerados são versionados em `public/data/` para que o build estático não dependa de ler `.xlsx` no CI.

---

## 3. Interface do Usuário, Fluxos e Persistência

### 3.1 Estrutura de Navegação e Tema
- **Página única estática (`/`)** montando uma ilha React principal (`client:load`), com navegação por abas sincronizada com `window.location.hash` (`#gerador`, `#verificador`, `#historico`, `#desdobramento`, `#salvos`). Isso garante carregamento único do módulo `.wasm` e dos JSONs históricos.
- **Cabeçalho:** banner temático da Mega da Virada (R$ 1 bilhão) + seletor global de modalidade (**Mega-Sena** em paleta verde-esmeralda/dourado; **Lotofácil** em paleta roxa) + indicador do último concurso carregado.

### 3.2 As 5 Abas Interativas
1. **Gerador (`#gerador`)**
   - Seleção da quantidade `N` (presets `1, 5, 10, 20, 50` + campo livre `1..500`).
   - Painel de heurísticas com switches individuais, descrição e campo numérico para tolerância de colisão (Mega-Sena: `3..6`, padrão `5`; Lotofácil: `11..15`, padrão `14`).
   - Lista de jogos gerados com dezenas ordenadas, soma, pares/ímpares, botão individual de **Copiar** e **Salvar**, além de botões em lote **Salvar todos** e **Exportar CSV**.
2. **Verificador (`#verificador`)**
   - Volante clicável (`1..60` para Mega-Sena, `1..25` para Lotofácil) + campo de texto para colar números separados por espaço, vírgula ou hífen.
   - Exibe banner de resultado (sorteado exatamente com concurso/data ou inédito), tabela de acertos parciais históricos, checklist das heurísticas e botão **Salvar jogo**.
3. **Histórico (`#historico`)**
   - Barra de filtros: número do concurso, texto de data e seleção/digitação de dezenas contidas.
   - Cards de estatísticas resumidas + tabela paginada (20 itens por página, ordem decrescente de concurso).
4. **Desdobramento (`#desdobramento`)**
   - Volante clicável para escolher `7..15` dezenas na Mega-Sena ou `16..20` na Lotofácil.
   - Contador em tempo real de combinações matemáticas `C(n, k)` antes da geração.
   - Toggle **"Filtrar pelas heurísticas ativas"** reutilizando o `HeuristicasPanel`.
   - Resultados paginados (50 por página) com resumo (`aprovadas / total C(n, k)`) e ações **Salvar página / todos** e **Exportar CSV**.
5. **Meus Jogos Salvos (`#salvos`)**
   - Persistência em `localStorage` sob a chave `loteria_saved_games_v1`:
     ```ts
     interface SavedGame {
       id: string;
       modalidade: "mega-sena" | "lotofacil";
       numeros: number[];
       origem: "gerado" | "verificador" | "desdobramento";
       nota?: string;
       createdAt: string; // ISO 8601
     }
     ```
   - Filtros por modalidade, edição rápida de nota, botão **"Verificar no histórico"** (abre `#verificador` já preenchido), exclusão individual/em massa e **Exportar CSV**.

### 3.3 Exportação CSV
- Função pura `exportGamesToCsv(games, filename)` em `src/lib/csv.ts`:
  - Adiciona BOM UTF-8 (`\uFEFF`) para abertura correta no Excel.
  - Cabeçalho: `modalidade,jogo,bola_1,...,bola_k,soma,pares,impares,origem,criado_em`.
  - Dispara download via `Blob` + URL temporária (`URL.revokeObjectURL` após clique).

---

## 4. Limites de Segurança, Tratamento de Erros e GitHub Pages

### 4.1 Limites e Tratamento de Erros
- **Teto de tentativas na geração:** máximo de `100.000` tentativas por jogo no `loteria-core`. Se não conseguir completar `N` jogos, retorna os jogos já encontrados acompanhados de uma mensagem explicativa orientando relaxar heurísticas ou aumentar a tolerância de colisão.
- **Teto combinatório no desdobramento:** validação dupla (UI + Rust) restringindo a `7..=15` números na Mega-Sena (`<= 5.005`) e `16..=20` na Lotofácil (`<= 15.504`).
- **Carregamento assíncrono do motor:** estado de loading claro durante o download/instanciação do `.wasm` e dos JSONs, com tela de erro amigável e botão **"Tentar novamente"** em caso de falha de rede.
- **Resiliência do `localStorage`:** leitura protegida contra JSON corrompido (reset seguro sem quebrar a tela) e captura de `QuotaExceededError` ao salvar listas grandes (exibindo aviso amigável e sugerindo exportar CSV).

### 4.2 Configuração GitHub Pages e CI/CD
- `astro.config.mjs`:
  - `output: 'static'`
  - `base`: lê `process.env.ASTRO_BASE ?? '/'` (no GitHub Actions recebe `/${{ github.event.repository.name }}` automaticamente).
  - `site`: lê `process.env.ASTRO_SITE` (no GitHub Actions recebe `https://${{ github.repository_owner }}.github.io`).
- Todas as requisições de assets estáticos (`mega-sena.json`, `lotofacil.json`) usam `${import.meta.env.BASE_URL}data/...`.
- Workflow `.github/workflows/deploy.yml`:
  - Acionado em `push` para `main` e `workflow_dispatch`.
  - Job `build`: instala Rust (`wasm32-unknown-unknown`), `wasm-pack`, compila `crates/loteria-wasm` para `src/wasm`, instala Node 22+, roda `npm ci`, `npm test` e `npm run build`, e envia `dist/` via `actions/upload-pages-artifact`.
  - Job `deploy`: publica via `actions/deploy-pages`.

---

## 5. Estratégia de Testes

1. **Testes Rust (`cargo test --workspace`):**
   - Cada heurística de Mega-Sena e Lotofácil (casos válidos e inválidos de borda).
   - Geração respeitando heurísticas selecionadas e erro/aviso ao atingir teto de tentativas.
   - Verificador detectando jogo exato, acertos parciais (Quina/Quadra; 11–14 pts) e diagnóstico de heurísticas.
   - Busca no histórico por concurso, data e dezenas contidas com paginação.
   - Desdobramento `C(n, k)` validando contagem exata (`C(7,6)=7`, `C(8,6)=28`, `C(16,15)=16`), ausência de duplicatas, filtro de heurísticas e rejeição acima do teto.
2. **Testes Frontend (`vitest`):**
   - `src/lib/storage.ts`: CRUD no `localStorage`, deduplicação, recuperação de JSON inválido e tratamento de erro de cota.
   - `src/lib/csv.ts`: formato de colunas, BOM UTF-8, escape de notas com vírgula/aspas.
   - `src/lib/parseNumbers.ts`: parsing de entradas livres (`01, 02 - 03 04`, duplicatas, fora do intervalo).
3. **Verificação de Build:**
   - `wasm-pack build crates/loteria-wasm --target web --release --out-dir ../../src/wasm`
   - `npm run build` (Astro static build sem erros) e smoke test com `astro preview`.
