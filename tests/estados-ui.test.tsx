/**
 * Estados de UI (A95/F75, fechamento 17/12/2026): carregando (loading da
 * varredura com role=status + aria-busy), vazio (empty: nenhum achado com
 * próxima ação) e erro (error com role=alert) — App real, invoke mockado.
 */
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import App from "../src/App";

describe("estados de UI", () => {
  beforeEach(() => invoke.mockReset());

  it("vazio: nenhum achado ainda, com próxima ação", () => {
    render(<App />);
    expect(screen.getByText(/Nenhum achado ainda/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Escanear pasta" })).toBeTruthy();
  });

  it("carregando: varredura anuncia loading e marca aria-busy", async () => {
    let liberar: (v: unknown) => void = () => undefined;
    invoke.mockReturnValue(new Promise((resolve) => { liberar = resolve; }));
    const { container } = render(<App />);
    fireEvent.change(screen.getByLabelText("Pasta do projeto"), { target: { value: "/tmp/app" } });
    fireEvent.click(screen.getByRole("button", { name: "Escanear pasta" }));
    expect(await screen.findByText(/carregando — escaneando/)).toBeTruthy();
    expect(container.querySelector("main")?.getAttribute("aria-busy")).toBe("true");
    liberar([]);
    expect(await screen.findByText(/Nenhum segredo encontrado/)).toBeTruthy();
  });

  it("erro: escanear sem pasta mostra role=alert com recuperação", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Escanear pasta" }));
    const alerta = await screen.findByRole("alert");
    expect(alerta.textContent).toContain("Informe a pasta a escanear");
    fireEvent.change(screen.getByLabelText("Pasta do projeto"), { target: { value: "/tmp/app" } });
    expect(screen.getByRole("button", { name: "Escanear pasta" })).toBeTruthy();
  });
});
