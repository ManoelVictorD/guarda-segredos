/**
 * Mascaramento no front-end (defesa em profundidade).
 *
 * O núcleo Rust já envia só o trecho mascarado; esta função existe para o
 * caso de um valor bruto chegar por engano a um componente: nada do que for
 * renderizado pode conter um segredo inteiro. Espelha `masking.rs`.
 */
export function maskSecret(secret: string): string {
  const chars = [...secret];
  if (chars.length <= 8) {
    return "•".repeat(Math.max(chars.length, 4));
  }
  const first = chars.slice(0, 4).join("");
  const last = chars.slice(chars.length - 4).join("");
  return `${first}${"•".repeat(chars.length - 8)}…${last}`;
}

/** Guarda: garante que um texto exibido não contém o segredo inteiro. */
export function hidesSecret(secret: string, displayed: string): boolean {
  if (!secret) return true;
  return !displayed.includes(secret);
}
