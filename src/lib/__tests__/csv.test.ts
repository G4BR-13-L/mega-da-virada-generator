import { describe, expect, it } from 'vitest';
import { buildCsvContent } from '../csv';

describe('buildCsvContent', () => {
  it('emits UTF-8 BOM, expected Mega-Sena header, and RFC-4180 escaped notes', () => {
    const csv = buildCsvContent(
      [
        {
          numeros: [4, 15, 22, 33, 47, 58],
          soma: 179,
          pares: 3,
          impares: 3,
          origem: 'gerado',
          nota: 'Bolão "top", firma',
          createdAt: '2026-12-10T18:00:00.000Z',
        },
      ],
      'mega-sena'
    );

    expect(csv.startsWith('\uFEFF')).toBe(true);
    const lines = csv.slice(1).trim().split('\n');
    expect(lines[0]).toBe(
      'modalidade,jogo,bola_1,bola_2,bola_3,bola_4,bola_5,bola_6,soma,pares,impares,origem,nota,criado_em'
    );
    expect(lines[1]).toBe(
      'mega-sena,1,04,15,22,33,47,58,179,3,3,gerado,"Bolão ""top"", firma",2026-12-10T18:00:00.000Z'
    );
  });
});
