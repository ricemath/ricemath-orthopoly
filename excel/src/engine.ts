import { OrthopolyError, STATUS } from "../../wasm/js/orthopoly.js";
import type { Orthopoly } from "../../wasm/js/orthopoly.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Orthopoly | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Orthopoly): void {
  current = value;
}

export function engine(): Orthopoly {
  if (!current) throw new Error("Excel engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** An Excel #N/A cell value with the reason (for an output that is unavailable). */
export function notAvailable(reason: string): Error {
  return errorFactory("#N/A", reason);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof OrthopolyError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.code === "no_value" ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason || error.code}`);
  }
}

/** Check a dimensionless degree before invoking the wrapper. */
export function degree(n: number): number {
  if (!Number.isInteger(n) || n < 0 || n > engine().maxOrder) {
    throw new OrthopolyError(
      STATUS.INVALID_INPUT,
      undefined,
      "n",
      "must be an integer in 0..MAX_ORDER",
    );
  }
  return n;
}
