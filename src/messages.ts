import type { Failure } from "./bindings/studio";

export function describe(failure: Failure): { text: string; detail?: string } {
  switch (failure.kind) {
    case "no_environment":
      return {
        text: `This folder has no Python environment. Redsun Studio looked for ${failure.expected}.`,
      };
    case "redsun_not_installed":
      return {
        text: "The environment in this folder does not have redsun installed.",
        detail: failure.detail,
      };
    case "command_failed":
      return {
        text: `redsun stopped with an error${
          typeof failure.code === "number" ? ` (exit code ${failure.code})` : ""
        }.`,
        detail: failure.detail,
      };
    case "timed_out":
      return {
        text: `redsun did not answer within ${failure.seconds} seconds, so Redsun Studio stopped it.`,
      };
    case "output_not_readable":
      return {
        text: "Redsun Studio could not read what redsun printed. The redsun in this folder may be newer or older than this version of Redsun Studio reads.",
        detail: `${failure.error}\n${failure.detail}`,
      };
  }
}
