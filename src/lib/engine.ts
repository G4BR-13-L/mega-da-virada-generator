import initWasm, { LoteriaEngine } from '../wasm/loteria_wasm.js';
import type {
  DesdobramentoOutput,
  GenerationOutput,
  HeuristicConfig,
  HeuristicInfo,
  Modalidade,
  ModalityStats,
  SearchFilter,
  SearchResult,
  VerificationResult,
} from './types';
import { resolveAssetUrl } from './url';

export interface LoteriaEngineClient {
  listarHeuristicas(modalidade: Modalidade): HeuristicInfo[];
  estatisticas(modalidade: Modalidade): ModalityStats;
  gerarJogos(
    modalidade: Modalidade,
    quantidade: number,
    configs?: HeuristicConfig[]
  ): GenerationOutput;
  verificarJogo(
    modalidade: Modalidade,
    numeros: number[],
    configs?: HeuristicConfig[]
  ): VerificationResult;
  buscarHistorico(modalidade: Modalidade, filtro: SearchFilter): SearchResult;
  desdobrarJogos(
    modalidade: Modalidade,
    numeros: number[],
    filtrar: boolean,
    configs?: HeuristicConfig[]
  ): DesdobramentoOutput;
}

let enginePromise: Promise<LoteriaEngineClient> | null = null;

export function resetLoteriaEngineCache(): void {
  enginePromise = null;
}

export function initLoteriaEngine(): Promise<LoteriaEngineClient> {
  if (enginePromise) return enginePromise;

  enginePromise = (async (): Promise<LoteriaEngineClient> => {
    const base = import.meta.env.BASE_URL ?? '/';
    const megaUrl = resolveAssetUrl(base, 'data/mega-sena.json');
    const lfUrl = resolveAssetUrl(base, 'data/lotofacil.json');

    const [, megaResp, lfResp] = await Promise.all([
      initWasm(),
      fetch(megaUrl),
      fetch(lfUrl),
    ]);

    if (!megaResp.ok) {
      throw new Error(`Falha ao carregar histórico da Mega-Sena (${megaResp.status}).`);
    }
    if (!lfResp.ok) {
      throw new Error(`Falha ao carregar histórico da Lotofácil (${lfResp.status}).`);
    }

    const [megaJson, lfJson] = await Promise.all([megaResp.text(), lfResp.text()]);
    const rawEngine = new LoteriaEngine(megaJson, lfJson);

    return {
      listarHeuristicas(modalidade) {
        return rawEngine.listar_heuristicas(modalidade) as HeuristicInfo[];
      },
      estatisticas(modalidade) {
        return rawEngine.estatisticas(modalidade) as ModalityStats;
      },
      gerarJogos(modalidade, quantidade, configs) {
        return rawEngine.gerar_jogos(
          modalidade,
          quantidade,
          configs ?? null
        ) as GenerationOutput;
      },
      verificarJogo(modalidade, numeros, configs) {
        return rawEngine.verificar_jogo(
          modalidade,
          new Uint8Array(numeros),
          configs ?? null
        ) as VerificationResult;
      },
      buscarHistorico(modalidade, filtro) {
        return rawEngine.buscar_historico(modalidade, filtro) as SearchResult;
      },
      desdobrarJogos(modalidade, numeros, filtrar, configs) {
        return rawEngine.desdobrar_jogos(
          modalidade,
          new Uint8Array(numeros),
          filtrar,
          configs ?? null
        ) as DesdobramentoOutput;
      },
    };
  })().catch((err) => {
    enginePromise = null;
    throw err;
  });

  return enginePromise;
}
