import { useEffect, useState } from "react";
import { api } from "../services/api";
export default function ProviderCredentials() {
  const [provider, setProvider] = useState("OpenAlex");
  const [secret, setSecret] = useState("");
  const [status, setStatus] = useState<{ provider: string; active: boolean }[]>(
    [],
  );
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let mounted = true;
    void api
      .credentialStatus()
      .then((s) => {
        if (mounted) setStatus(s);
      })
      .catch((e) => {
        if (mounted) setError(String(e));
      });
    return () => {
      mounted = false;
    };
  }, []);
  async function configure(action: string) {
    setBusy(true);
    setError("");
    setMessage("");
    const value = action === "save" ? secret : undefined;
    setSecret("");
    try {
      await api.configureCredential(provider, action, value);
      setStatus(await api.credentialStatus());
      setMessage(
        action === "remove"
          ? "Saved key removed."
          : action === "deactivate"
            ? "Using anonymous access."
            : "Key active for this session. New requests use it; existing search snapshots remain unchanged.",
      );
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <section className="provider-credentials">
      <h3>Provider API credentials</h3>
      <p>
        Keys are saved in your OS credential store. Use a saved key to activate
        it for this app session; startup uses anonymous access. Keys are sent
        only to the selected provider. Provider quotas and account charges may
        apply.
      </p>
      <label>
        Credential provider
        <select
          disabled={busy}
          value={provider}
          onChange={(e) => {
            setProvider(e.target.value);
            setSecret("");
            setMessage("");
            setError("");
          }}
        >
          <option>OpenAlex</option>
          <option>Crossref</option>
        </select>
      </label>
      <p>
        {status.find((s) => s.provider === provider)?.active
          ? "Key active"
          : "Anonymous access"}
      </p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void configure("save");
        }}
      >
        <label>
          API key
          <input
            type="password"
            autoComplete="off"
            spellCheck={false}
            maxLength={1024}
            value={secret}
            onChange={(e) => setSecret(e.target.value)}
            disabled={busy}
          />
        </label>
        <button disabled={busy || !secret}>Save and activate key</button>
      </form>
      <div className="citation-view-controls">
        <button disabled={busy} onClick={() => void configure("activate")}>
          Use saved key
        </button>
        <button disabled={busy} onClick={() => void configure("deactivate")}>
          Use anonymous access
        </button>
        <button disabled={busy} onClick={() => void configure("remove")}>
          Remove saved key
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
      {message && <p role="status">{message}</p>}
      <p>
        Linux requires an unlocked Secret Service store; Windows uses Credential
        Manager and macOS uses Keychain. Crossref keys are for Metadata Plus.
        Europe PMC needs no API key for this integration.
      </p>
    </section>
  );
}
