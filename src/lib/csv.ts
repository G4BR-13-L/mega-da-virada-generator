import type { CsvGameRow, Modalidade } from './types';

function escapeCsvCell(value: string): string {
  if (/[",\r\n]/.test(value)) {
    return `"${value.replace(/"/g, '""')}"`;
  }
  return value;
}

export function buildCsvContent(games: CsvGameRow[], modality: Modalidade): string {
  const ballCount = modality === 'mega-sena' ? 6 : 15;
  const ballHeaders = Array.from({ length: ballCount }, (_, i) => `bola_${i + 1}`);
  const header = [
    'modalidade',
    'jogo',
    ...ballHeaders,
    'soma',
    'pares',
    'impares',
    'origem',
    'nota',
    'criado_em',
  ].join(',');

  const rows = games.map((game, idx) => {
    const sorted = [...game.numeros].sort((a, b) => a - b);
    const balls = Array.from({ length: ballCount }, (_, i) =>
      sorted[i] !== undefined ? String(sorted[i]).padStart(2, '0') : ''
    );
    const cells = [
      modality,
      String(idx + 1),
      ...balls,
      String(game.soma),
      String(game.pares),
      String(game.impares),
      game.origem,
      game.nota ?? '',
      game.createdAt ?? new Date().toISOString(),
    ];
    return cells.map(escapeCsvCell).join(',');
  });

  return `\uFEFF${[header, ...rows].join('\n')}\n`;
}

export function downloadCsv(games: CsvGameRow[], modality: Modalidade, filename: string): void {
  const content = buildCsvContent(games, modality);
  const blob = new Blob([content], { type: 'text/csv;charset=utf-8;' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
}
