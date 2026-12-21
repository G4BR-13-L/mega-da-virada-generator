import type { Modalidade, SavedGame } from './types';

export const STORAGE_KEY = 'loteria_saved_games_v1';

function gameKey(modalidade: Modalidade, numeros: number[]): string {
  const sorted = [...numeros].sort((a, b) => a - b);
  return `${modalidade}:${sorted.join('-')}`;
}

function generateId(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  return `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

export function loadSavedGames(): SavedGame[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is SavedGame =>
        item &&
        typeof item === 'object' &&
        typeof item.id === 'string' &&
        (item.modalidade === 'mega-sena' || item.modalidade === 'lotofacil') &&
        Array.isArray(item.numeros)
    );
  } catch {
    return [];
  }
}

function persistGames(games: SavedGame[]): { ok: boolean; error?: string } {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(games));
    return { ok: true };
  } catch {
    return {
      ok: false,
      error:
        'Não foi possível salvar no navegador (limite de armazenamento atingido). Exporte os jogos em CSV ou remova jogos antigos.',
    };
  }
}

export function saveGames(
  incoming: Array<Omit<SavedGame, 'id' | 'createdAt'>>
): { saved: SavedGame[]; addedCount: number; error?: string } {
  const existing = loadSavedGames();
  const seen = new Set(existing.map((g) => gameKey(g.modalidade, g.numeros)));
  const now = new Date().toISOString();
  const toAdd: SavedGame[] = [];

  for (const item of incoming) {
    const sorted = [...item.numeros].sort((a, b) => a - b);
    const key = gameKey(item.modalidade, sorted);
    if (seen.has(key)) continue;
    seen.add(key);
    toAdd.push({
      id: generateId(),
      modalidade: item.modalidade,
      numeros: sorted,
      origem: item.origem,
      nota: item.nota,
      createdAt: now,
    });
  }

  const next = [...toAdd, ...existing];
  const res = persistGames(next);
  if (!res.ok) {
    return { saved: existing, addedCount: 0, error: res.error };
  }
  return { saved: next, addedCount: toAdd.length };
}

export function deleteSavedGame(id: string): SavedGame[] {
  const next = loadSavedGames().filter((g) => g.id !== id);
  persistGames(next);
  return next;
}

export function updateSavedGameNote(id: string, nota: string): SavedGame[] {
  const next = loadSavedGames().map((g) =>
    g.id === id ? { ...g, nota: nota.trim() || undefined } : g
  );
  persistGames(next);
  return next;
}

export function clearSavedGames(): void {
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Ignore storage errors when clearing
  }
}
