import type { Failure } from "./bindings/studio";

export function describe(failure: Failure): { text: string; detail?: string } {
  switch (failure.kind) {
    case "no_environment":
      return {
        text: `This folder has no Python environment. Redsun Studio looked for ${failure.expected}.`,
      };
    case "redsun_not_installed":
      return {
        text: "redsun could not start in this folder's environment. It may not be installed, or a package it needs may be missing or broken.",
        detail: failure.detail,
      };
    case "command_failed":
      return {
        text:
          typeof failure.code === "number"
            ? `redsun stopped with an error (exit code ${failure.code}).`
            : "redsun could not be run.",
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

const failureKinds: Record<Failure["kind"], true> = {
  no_environment: true,
  redsun_not_installed: true,
  command_failed: true,
  timed_out: true,
  output_not_readable: true,
};

function isFailure(value: unknown): value is Failure {
  return (
    typeof value === "object" &&
    value !== null &&
    "kind" in value &&
    typeof value.kind === "string" &&
    Object.hasOwn(failureKinds, value.kind)
  );
}

export function describeError(error: unknown): { text: string; detail?: string } {
  if (isFailure(error)) return describe(error);
  return {
    text: "Redsun Studio could not read this folder.",
    detail:
      typeof error === "object" && error !== null && !(error instanceof Error)
        ? JSON.stringify(error)
        : String(error),
  };
}
