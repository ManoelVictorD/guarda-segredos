/**
 * Testes antecipatórios (A109/F92, fechamento 17/12/2026):
 * - metamórfico: alongar o segredo nunca revela mais que 4+4 caracteres;
 *   a máscara nunca contém o segredo inteiro (hidesSecret).
 * - combinatorial: comprimentos 0–64 mascaram sem vazar o miolo.
 */
import { describe, expect, it } from "vitest";
import { hidesSecret, maskSecret } from "../src/lib/masking";

describe("antecipatórios", () => {
  it("combinatorial: nenhum comprimento vaza o segredo", () => {
    for (let n = 1; n <= 64; n++) {
      const segredo = "Ab3$".repeat(16).slice(0, n) + "Z";
      const mascara = maskSecret(segredo);
      expect(hidesSecret(segredo, mascara)).toBe(true);
      expect(mascara.length).toBeLessThanOrEqual(14);
    }
  });
  it("metamórfico: miolo diferente, mesma máscara (comprimento oculto)", () => {
    const a = maskSecret("abcd" + "x".repeat(30) + "wxyz");
    const b = maskSecret("abcd" + "y".repeat(12) + "wxyz");
    expect(a).toBe(b);
  });
});
