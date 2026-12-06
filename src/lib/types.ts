/** Tipos do front-end. Espelham as structs serializáveis do núcleo Rust.
 *
 * Atenção: o front-end NUNCA recebe o segredo inteiro — o campo `secret`
 * do Rust é excluído da serialização. O que chega aqui é só o `masked`
 * (prefixo…sufixo). */

export type LiveStatus = "unknown" | "alive" | "dead" | "manual";

export type FindingStatus = "pending" | "fixed" | "ignored";

export interface Finding {
  id: string;
  file: string;
  line: number;
  column: number;
  rule_id: string;
  rule_name: string;
  provider: string;
  /** Trecho mascarado — o único texto do segredo que o front vê. */
  masked: string;
  severity: "high" | "medium";
  live: LiveStatus;
  status: FindingStatus;
  ignore_reason: string | null;
  commit: string | null;
}

export const LIVE_LABEL: Record<LiveStatus, string> = {
  unknown: "Não verificada",
  alive: "Viva — revogue já!",
  dead: "Morta",
  manual: "Verificar manualmente",
};
