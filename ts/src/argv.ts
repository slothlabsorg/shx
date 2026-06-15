/**
 * Build an argv array from a tagged-template invocation.
 *
 * The key safety property: **static text is the only thing that is tokenized**.
 * Interpolated values are inserted verbatim as argument data — never split on
 * whitespace, never interpreted by a shell. This makes
 *
 * ```ts
 * sh`kubectl delete pod ${userInput}`
 * ```
 *
 * injection-proof: `userInput` is always exactly one argument, even if it
 * contains spaces, `;`, `$(...)`, or quotes.
 *
 * Rules:
 *  - Whitespace in the static parts separates arguments.
 *  - A value adjacent to non-whitespace static text joins it into one token,
 *    so `--name=${x}` and `${prefix}-suffix` behave as expected.
 *  - An array interpolates as multiple separate arguments.
 *  - `null`/`undefined` are rejected (almost always a bug).
 */
export function buildArgv(
  strings: TemplateStringsArray,
  values: readonly unknown[],
): string[] {
  const tokens: string[] = [];
  let buf = "";
  let hasToken = false;

  const flush = (): void => {
    if (hasToken) {
      tokens.push(buf);
      buf = "";
      hasToken = false;
    }
  };

  const appendScalar = (value: string): void => {
    buf += value;
    hasToken = true;
  };

  for (let i = 0; i < strings.length; i++) {
    const segment = strings[i] ?? "";
    let j = 0;
    while (j < segment.length) {
      const ch = segment[j]!;
      if (/\s/.test(ch)) {
        flush();
        while (j < segment.length && /\s/.test(segment[j]!)) j++;
      } else {
        appendScalar(ch);
        j++;
      }
    }

    if (i < values.length) {
      appendValue(values[i], appendScalar, flush);
    }
  }

  flush();
  return tokens;
}

function appendValue(
  value: unknown,
  appendScalar: (s: string) => void,
  flush: () => void,
): void {
  if (value === null || value === undefined) {
    throw new TypeError(
      `shx: refusing to interpolate ${String(value)} into a command (likely a bug)`,
    );
  }
  if (Array.isArray(value)) {
    for (const item of value) {
      appendScalar(stringify(item));
      flush();
    }
    return;
  }
  appendScalar(stringify(value));
}

function stringify(value: unknown): string {
  switch (typeof value) {
    case "string":
      return value;
    case "number":
    case "bigint":
    case "boolean":
      return String(value);
    default:
      throw new TypeError(
        `shx: cannot interpolate value of type ${typeof value}; pass a string, number, boolean, or array of those`,
      );
  }
}
