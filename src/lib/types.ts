export type Modalidade = 'mega-sena' | 'lotofacil';

export type GameOrigin = 'gerado' | 'verificador' | 'desdobramento';

export interface DrawRecord {
  concurso: number;
  data: string;
  bolas: number[];
}

export interface HeuristicInfo {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
  tolerancia_padrao: number | null;
}

export interface HeuristicConfig {
  id: string;
  enabled: boolean;
  tolerancia?: number;
}

export interface HeuristicCheck {
  id: string;
  name: string;
  enabled: boolean;
  passed: boolean;
}

export interface ModalityStats {
  total_concursos: number;
  ultimo_concurso: number;
  ultima_data: string;
  soma_min: number;
  soma_max: number;
}

export interface GeneratedGame {
  numeros: number[];
  soma: number;
  pares: number;
  impares: number;
}

export interface GenerationOutput {
  jogos: GeneratedGame[];
  tentativas_totais: number;
  aviso?: string | null;
}

export interface PartialHitGroup {
  acertos: number;
  total: number;
  concursos: DrawRecord[];
}

export interface VerificationResult {
  numeros: number[];
  soma: number;
  pares: number;
  impares: number;
  ja_sorteado: DrawRecord | null;
  acertos_parciais: PartialHitGroup[];
  heuristicas: HeuristicCheck[];
}

export interface SearchFilter {
  concurso?: number | null;
  data?: string | null;
  dezenas?: number[];
  page?: number;
  page_size?: number;
}

export interface SearchResult {
  total: number;
  page: number;
  page_size: number;
  items: DrawRecord[];
}

export interface DesdobramentoOutput {
  total_combinacoes: number;
  total_aprovadas: number;
  jogos: GeneratedGame[];
  aviso?: string | null;
}

export interface SavedGame {
  id: string;
  modalidade: Modalidade;
  numeros: number[];
  origem: GameOrigin;
  nota?: string;
  createdAt: string;
}

export interface CsvGameRow {
  numeros: number[];
  soma: number;
  pares: number;
  impares: number;
  origem: GameOrigin;
  nota?: string;
  createdAt?: string;
}
