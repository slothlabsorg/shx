/**
 * Standalone, reusable parsers for command output. Use them with
 * {@link Command.parse} or on their own:
 *
 * ```ts
 * const rows = await sh`cat data.csv`.parse(parsers.csv);
 * ```
 */
export const parsers = {
  /** Parse JSON, typed as `T`. */
  json<T = unknown>(stdout: string): T {
    return JSON.parse(stdout) as T;
  },

  /** Non-empty lines, with trailing `\r` stripped. */
  lines(stdout: string): string[] {
    return stdout.split(/\r?\n/).filter((line) => line.length > 0);
  },

  /** Trimmed whole-output string. */
  trimmed(stdout: string): string {
    return stdout.trim();
  },

  /**
   * Whitespace-delimited columns — handy for the many CLIs that print aligned
   * tables (`kubectl get`, `docker ps`, `ps aux`). One string[] per line.
   */
  columns(stdout: string): string[][] {
    return parsers.lines(stdout).map((line) => line.trim().split(/\s+/));
  },

  /**
   * First regex match group, or `null` if the pattern does not match. With a
   * named/indexed capture, returns that group; otherwise the whole match.
   */
  match(pattern: RegExp): (stdout: string) => string | null {
    return (stdout) => {
      const m = stdout.match(pattern);
      if (!m) return null;
      return m[1] ?? m[0];
    };
  },

  /** RFC-4180-ish CSV: handles quoted fields, escaped quotes, and newlines. */
  csv(stdout: string): string[][] {
    const rows: string[][] = [];
    let row: string[] = [];
    let field = "";
    let inQuotes = false;

    for (let i = 0; i < stdout.length; i++) {
      const ch = stdout[i]!;
      if (inQuotes) {
        if (ch === '"') {
          if (stdout[i + 1] === '"') {
            field += '"';
            i++;
          } else {
            inQuotes = false;
          }
        } else {
          field += ch;
        }
        continue;
      }
      switch (ch) {
        case '"':
          inQuotes = true;
          break;
        case ",":
          row.push(field);
          field = "";
          break;
        case "\r":
          break;
        case "\n":
          row.push(field);
          rows.push(row);
          row = [];
          field = "";
          break;
        default:
          field += ch;
      }
    }
    // Flush trailing field/row when the input has no final newline.
    if (field.length > 0 || row.length > 0) {
      row.push(field);
      rows.push(row);
    }
    return rows;
  },
} as const;
