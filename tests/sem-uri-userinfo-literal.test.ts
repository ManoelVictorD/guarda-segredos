// @vitest-environment node
// Regressão (21/12/2026, auditoria quíntupla frente D): o scan agendado
// do TruffleHog (histórico completo, run 50789190713) reprovou com 4
// achados unverified de URI placeholder com userinfo em fixtures
// antigos (verified=0, host de exemplo). O literal já tinha saído do
// HEAD (montado em pedaços); esta trava barra a reincidência no HEAD:
// nenhuma URI de banco com usuário e senha literais em um único literal
// nos fontes Rust, nos testes e no README. Fixture novo monta em
// pedaços (concat!/format!), nunca o literal inteiro.
import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const RAIZ = join(dirname(fileURLToPath(import.meta.url)), "..");

// Padrão montado em pedaços para o próprio teste não conter o literal.
const ESQUEMAS = ["postgres", "postgresql", "mysql", "mongodb", "redis", "amqp"];
const URI_USERINFO_LITERAL = new RegExp(
  "(?:" + ESQUEMAS.join("|") + "):" + "//" + "[^\\s\"'{}:]+:[^\\s\"'{}@]+@",
);

function arquivosRust(dir: string, prefixo: string): string[] {
  const out: string[] = [];
  for (const nome of readdirSync(dir)) {
    const caminho = join(dir, nome);
    const rel = prefixo + "/" + nome;
    if (statSync(caminho).isDirectory()) {
      out.push(...arquivosRust(caminho, rel));
    } else if (nome.endsWith(".rs")) {
      out.push(rel);
    }
  }
  return out;
}

describe("sem URI com userinfo literal (regressão TruffleHog 21/12)", () => {
  it("o padrão pega o literal antigo e ignora o montado em pedaços", () => {
    const antigo = ["postgres:", "//usuario:senha@", "db.exemplo.com/app"].join("");
    const emPedacos = 'concat!("postgres://", "usuario:{}@db.exemplo.com/app")';
    expect(URI_USERINFO_LITERAL.test(antigo)).toBe(true);
    expect(URI_USERINFO_LITERAL.test(emPedacos)).toBe(false);
  });

  it("nenhum fonte Rust nem o README traz o literal no HEAD", () => {
    const alvos = [
      ...arquivosRust(join(RAIZ, "src-tauri", "src"), "src-tauri/src"),
      ...arquivosRust(join(RAIZ, "src-tauri", "tests"), "src-tauri/tests"),
      "README.md",
    ];
    const ofensores = alvos.filter((rel) =>
      URI_USERINFO_LITERAL.test(readFileSync(join(RAIZ, rel), "utf8")),
    );
    expect(ofensores).toEqual([]);
  });
});
