import { LIVE_LABEL, type Finding } from "../lib/types";

interface Props {
  findings: Finding[];
  busyId: string | null;
  onVerify: (finding: Finding) => void;
  onFix: (finding: Finding) => void;
  onIgnore: (finding: Finding) => void;
}

export default function FindingsTable({
  findings,
  busyId,
  onVerify,
  onFix,
  onIgnore,
}: Props) {
  if (findings.length === 0) {
    return (
      <div className="empty" role="status">
        <p className="empty-prompt">$ guarda-segredos --scan</p>
        <p>
          Nenhum achado ainda. Escolha uma pasta e clique em “Escanear pasta” —
          ou escaneie o histórico Git de um repositório.
        </p>
      </div>
    );
  }

  const pending = findings.filter((f) => f.status === "pending").length;

  return (
    <section aria-label="Achados">
      <p className="summary">
        <strong>{findings.length}</strong> achado(s) —{" "}
        <strong className="pending-count">{pending}</strong> pendente(s).
      </p>
      <div className="table-wrap">
      <table className="findings">
        <thead>
          <tr>
            <th>Arquivo</th>
            <th>Linha</th>
            <th>Tipo</th>
            <th>Severidade</th>
            <th>Trecho (mascarado)</th>
            <th>Chave viva?</th>
            <th>Status</th>
            <th>Ações</th>
          </tr>
        </thead>
        <tbody>
          {findings.map((f) => {
            const busy = busyId === f.id;
            const isHistory = f.commit !== null;
            return (
              <tr key={f.id} className={`${f.status === "pending" ? "row-pending " : ""}row-sev-${f.severity}`}>
                <td className="file" title={f.file}>
                  {f.file}
                  {isHistory && f.commit && (
                    <span className="commit" title={`Commit ${f.commit}`}>
                      {" "}
                      @{f.commit.slice(0, 7)}
                    </span>
                  )}
                </td>
                <td className="mono-cell">{f.line}</td>
                <td className="rule">{f.rule_name}</td>
                <td>
                  <span className={`sev sev-${f.severity}`}>
                    {f.severity === "high" ? "▲ Alta" : "◆ Média"}
                  </span>
                </td>
                {/* O segredo nunca aparece inteiro: só o mascarado. */}
                <td>
                  <code>{f.masked}</code>
                </td>
                <td>
                  <span className={`live live-${f.live}`}>{LIVE_LABEL[f.live]}</span>
                </td>
                <td>
                  {f.status === "pending" && <span className="status-badge st-pending">○ Pendente</span>}
                  {f.status === "fixed" && <span className="status-badge st-fixed">✓ Corrigido</span>}
                  {f.status === "ignored" && (
                    <span className="status-badge st-ignored">
                      {`— Ignorado${f.ignore_reason ? ` — ${f.ignore_reason}` : ""}`}
                    </span>
                  )}
                </td>
                <td className="actions">
                  {f.status === "pending" && (
                    <>
                      {f.live !== "manual" && (
                        <button
                          type="button"
                          className="btn btn-ghost btn-sm"
                          disabled={busy}
                          onClick={() => onVerify(f)}
                          title="Consulta o GitHub para saber se a chave ainda funciona. Só com o seu clique — nada é verificado sozinho."
                        >
                          Verificar
                        </button>
                      )}
                      {!isHistory && (
                        <button
                          type="button"
                          className="btn btn-sm"
                          disabled={busy}
                          onClick={() => onFix(f)}
                          title="Substitui o segredo por variável de ambiente (com backup .bak) e adiciona a entrada no .env.example."
                        >
                          Corrigir
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        disabled={busy}
                        onClick={() => onIgnore(f)}
                        title="Marca como ignorado e registra a justificativa."
                      >
                        Ignorar
                      </button>
                    </>
                  )}
                  {isHistory && f.status === "pending" && (
                    <span className="hint">
                      Achado do histórico: reescreva o histórico com{" "}
                      <code>git filter-repo</code> e gire a chave.
                    </span>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      </div>
    </section>
  );
}
