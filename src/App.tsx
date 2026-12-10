import { createSignal, For, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { Entry, PluginsReport } from "./bindings/studio";
import { describeError } from "./messages";

type Message = { text: string; detail?: string };
type Outcome = { report: PluginsReport } | { message: Message };

function groups(entries: Entry[]): [string, Entry[]][] {
  const byGroup = new Map<string, Entry[]>();
  for (const entry of entries) {
    byGroup.set(entry.group, [...(byGroup.get(entry.group) ?? []), entry]);
  }
  return [...byGroup];
}

function Report(props: { report: PluginsReport }) {
  return (
    <>
      <p>redsun {props.report.redsun_version}</p>
      <Show
        when={props.report.plugins.length > 0 || props.report.refusals.length > 0}
        fallback={<p>No plugins are installed in this environment.</p>}
      >
        <Show when={props.report.plugins.length > 0}>
          <table>
            <thead>
              <tr>
                <th>Plugin</th>
                <th>Distribution</th>
                <th>Version</th>
              </tr>
            </thead>
            <For each={props.report.plugins}>
              {(plugin) => (
                <tbody>
                  <tr>
                    <td>{plugin.plugin_name}</td>
                    <td>{plugin.distribution ?? "-"}</td>
                    <td>{plugin.version ?? "-"}</td>
                  </tr>
                  <tr>
                    <td colspan="3">
                      <For each={groups(plugin.entries)}>
                        {([group, entries]) => (
                          <>
                            <h4>{group}</h4>
                            <ul>
                              <For each={entries}>
                                {(entry) => (
                                  <li>
                                    {entry.plugin_id} ({entry.class ?? entry.module ?? "-"})
                                  </li>
                                )}
                              </For>
                            </ul>
                          </>
                        )}
                      </For>
                    </td>
                  </tr>
                </tbody>
              )}
            </For>
          </table>
        </Show>
        <Show when={props.report.refusals.length > 0}>
          <h2>Refused</h2>
          <table>
            <thead>
              <tr>
                <th>Kind</th>
                <th>Where</th>
                <th>Message</th>
              </tr>
            </thead>
            <tbody>
              <For each={props.report.refusals}>
                {(refusal) => (
                  <tr>
                    <td>{refusal.kind}</td>
                    <td>{refusal.where}</td>
                    <td>{refusal.message}</td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </Show>
      </Show>
    </>
  );
}

function Failed(props: { message: Message }) {
  return (
    <>
      <p>{props.message.text}</p>
      <Show when={props.message.detail}>
        {(detail) => <pre>{detail()}</pre>}
      </Show>
    </>
  );
}

export default function App() {
  const [folder, setFolder] = createSignal<string | null>(null);
  const [outcome, setOutcome] = createSignal<Outcome | null>(null);
  const report = () => {
    const o = outcome();
    return o && "report" in o ? o.report : undefined;
  };
  const message = () => {
    const o = outcome();
    return o && "message" in o ? o.message : undefined;
  };

  let latestRead = 0;

  async function choose() {
    let picked: string | null;
    try {
      picked = await open({ directory: true });
    } catch (error) {
      ++latestRead;
      setFolder(null);
      setOutcome({ message: describeError(error) });
      return;
    }
    if (picked === null) return;
    const read = ++latestRead;
    setFolder(picked);
    setOutcome(null);
    let result: Outcome;
    try {
      result = { report: await invoke<PluginsReport>("read_plugins", { folder: picked }) };
    } catch (error) {
      result = { message: describeError(error) };
    }
    if (read === latestRead) setOutcome(result);
  }

  return (
    <main>
      <h1>Redsun Studio</h1>
      <button type="button" onClick={choose}>
        Choose a session folder
      </button>
      <Show when={folder()}>
        {(path) => (
          <>
            <p class="folder">{path()}</p>
            <Show when={outcome() === null}>
              <p>Reading...</p>
            </Show>
          </>
        )}
      </Show>
      <Show when={report()}>{(r) => <Report report={r()} />}</Show>
      <Show when={message()}>{(m) => <Failed message={m()} />}</Show>
    </main>
  );
}
