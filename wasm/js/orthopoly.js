/** @typedef {Float64Array | Float32Array} NumericArray */
/** @typedef {import('./orthopoly.d.ts').Family} Family */
/**
 * @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory} &
 * Record<`rm_orthopoly_wasm_${string}`, (...args: number[]) => number>} WasmExports
 */
/** Heterogeneous routines are registered here, not invoked through this type.
 * @typedef {Record<string, (...args: never[]) => unknown>} RoutineRegistry
 */
/** @typedef {{version: string, maxOrder: number, exports: WebAssembly.Exports, f64: Object, f32: Object}} Orthopoly */
/** Status values shared with the WebAssembly ABI. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, ORDER_TOO_LARGE: 2, LENGTH_MISMATCH: 3,
  EMPTY_SLICE: 4, NO_CONVERGENCE: 5, NULL_POINTER: 6, PANIC: 7,
  UNKNOWN_ERROR: 8, UNKNOWN_FAMILY: 9, UNKNOWN_ROUTINE: 100,
});
const statusNames = Object.fromEntries(Object.entries(STATUS).map(([k, v]) => [v, k.toLowerCase()]));

/** Structured error returned by the wrapper or WebAssembly module. */
export class OrthopolyError extends Error {
  /**
   * @param {number} status ABI status.
   * @param {string} code Status name.
   * @param {string} input Argument name.
   * @param {string} reason Explanation.
   * @param {number} value Offending order or length.
   * @param {number} limit Maximum or expected length.
   */
  constructor(status, code = statusNames[status], input = "", reason = "", value = 0, limit = 0) {
    super(`${code} (status ${status})` + (input || reason ? `: ${input} ${reason}` : ""));
    this.name = "OrthopolyError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.value = value;
    this.limit = limit;
  }
}

/** File name of the module that the npm package ships next to this file. */
export const WASM_FILE = "orthopoly.wasm";

/**
 * Read the packaged module: from the file system for a file: URL (Node), else with fetch (browser).
 * @returns {Promise<BufferSource>} Module bytes.
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: browsers and bundlers never resolve the Node built-ins.
    const fsName = "node:fs/promises", urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {BufferSource} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module, without imports. With no argument, load the module
 * packaged next to this file.
 * @param {BufferSource | WebAssembly.Module} [source] Module bytes or compiled module.
 * @returns {Promise<Orthopoly>} Metadata, raw exports, and both precision interfaces.
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const loaded = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (await WebAssembly.instantiate(source, {}));
  const e = /** @type {WasmExports} */ ((loaded instanceof WebAssembly.Instance ? loaded : loaded.instance).exports);
  const maxOrder = Number(e.rm_orthopoly_wasm_max_order());
  /** @param {number} ptr @param {number} length */
  const text = (ptr, length) => {
    const bytes = new Uint8Array(e.memory.buffer, ptr, length);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  /** @param {number} ptr */
  const cstring = ptr => text(ptr, e.memory.buffer.byteLength - ptr);
  /** @param {number} status @returns {never} */
  const fail = (status, input = "", reason = "", value = 0, limit = 0) => {
    throw new OrthopolyError(status, statusNames[status], input, reason, value, limit);
  };
  /** @param {number} n @param {string} name */
  const integer = (n, name) => {
    if (!Number.isInteger(n) || n < 0 || n > 4294967295) fail(1, name, "must be a u32 integer");
    return n;
  };
  /** @param {number} n */
  const length = (n, name = "count") => {
    integer(n, name);
    if (n > maxOrder + 1) fail(2, name, "", n, maxOrder + 1);
    return n;
  };
  /** @param {number} expected @param {number} found @param {string} name */
  const equal = (expected, found, name) => {
    if (expected !== found) fail(3, name, "", found, expected);
  };
  /** @param {number} status */
  const check = status => {
    if (status === 0) return;
    const ptr = e.rm_orthopoly_wasm_error_ptr();
    const d = new DataView(e.memory.buffer, ptr, 104);
    const value = Number(d.getBigUint64(0, true)), limit = Number(d.getBigUint64(8, true));
    const recorded = d.getInt32(16, true);
    const input = text(ptr + 20, 20), reason = text(ptr + 40, 64);
    throw new OrthopolyError(recorded, cstring(e.rm_orthopoly_wasm_status_name(status)), input, reason, value, limit);
  };
  const familyNames = ["legendre", "chebyshevT", "chebyshevU", "hermiteH", "hermiteHe", "laguerre", "gegenbauer", "jacobi"];
  /** @param {Family} f @returns {[number, number, number]} */
  const family = f => {
    const code = familyNames.indexOf(f?.name);
    if (code < 0) fail(9);
    // The validated family code selects which parameter properties exist.
    return [code,
      code === 6 ? /** @type {{lambda: number}} */ (f).lambda : code >= 5 ? /** @type {{alpha: number}} */ (f).alpha : 0,
      code === 7 ? /** @type {{beta: number}} */ (f).beta : 0];
  };
  /** @param {Float64ArrayConstructor | Float32ArrayConstructor} ArrayType @param {string} suffix */
  const make = (ArrayType, suffix) => {
    const r = /** @type {RoutineRegistry} */ ({}), bytes = ArrayType.BYTES_PER_ELEMENT;
    /** @param {string} name @param {...number} args */
    const call = (name, ...args) => check(e[`rm_orthopoly_wasm_${name}${suffix}`](...args));
    const result = () => new ArrayType(e.memory.buffer, e[`rm_orthopoly_wasm_result_ptr${suffix}`](), 2);
    // Allocate everything before creating views: any allocation can grow memory.
    /**
     * @template T
     * @param {number[]} sizes
     * @param {[number, ArrayLike<number>][]} inputs
     * @param {(ptrs: number[], copy: (i: number) => NumericArray) => T} action
     * @returns {T}
     */
    const buffers = (sizes, inputs, action) => {
      /** @type {number[]} */
      const ptrs = [];
      try {
        for (const n of sizes) {
          const ptr = n === 0 ? 0 : e.rm_orthopoly_wasm_alloc(n * bytes);
          if (n > 0 && ptr === 0) throw new RangeError("out of memory");
          ptrs.push(ptr);
        }
        /** @param {number} i */
        const view = i => new ArrayType(e.memory.buffer, ptrs[i], sizes[i]);
        for (const [i, input] of inputs) view(i).set(input);
        return action(ptrs, i => view(i).slice());
      } finally {
        ptrs.forEach((ptr, i) => { if (ptr) e.rm_orthopoly_wasm_free(ptr, sizes[i] * bytes); });
      }
    };
    const inputNames = [["x"], ["x"], ["x"], ["x"], ["x"], ["x"], ["alpha", "x"], ["lambda", "x"], ["alpha", "beta", "x"]];
    const unavailableReason = "no valid standard deviation for this output";
    /** Normalize one argument to a value and a standard deviation. @param {unknown} arg @param {string} input */
    const measuredInput = (arg, input) => {
      if (typeof arg === "number") return [arg, 0];
      const rec = /** @type {Record<string | symbol, unknown>} */ (arg);
      if (typeof arg === "object" && arg !== null &&
          (rec[Symbol.for("ricemath.uncertain")] !== undefined || rec.constructor?.name === "Uncertain" || "gradient" in rec)) {
        fail(1, input, "is a RiceMath Uncertain object: passing it would lose correlation; pass { value, stdDev } and use the gradient");
      }
      if (typeof arg !== "object" || arg === null || typeof rec.value !== "number" || typeof rec.stdDev !== "number") {
        return fail(1, input, "must be a number or { value, stdDev } with numbers");
      }
      return [rec.value, rec.stdDev];
    };
    /**
     * Propagate measured inputs through the C uncertainty ABI (independent inputs).
     * @param {number} code @param {boolean} pair @param {unknown[]} args
     */
    const measured = (code, pair, args) => {
      const names = inputNames[code], count = names.length, outs = pair ? 2 : 1;
      if (args.length !== count + 1) fail(1, "args", `expected ${count + 1} arguments`);
      const n = integer(/** @type {number} */ (args[0]), "n");
      /** @type {number[]} */ const vals = [];
      /** @type {number[]} */ const devs = [];
      names.forEach((nm, i) => { const [v, d] = measuredInput(args[i + 1], nm); vals.push(v); devs.push(d); });
      return buffers([count, count, outs, outs, outs, outs * count], [[0, vals], [1, devs]], ([pv, ps, ov, os, on, og], copy) => {
        check(e[`rm_orthopoly_wasm_propagate${suffix}`](code, pair ? 1 : 0, n, pv, ps, 0, ov, os, on, og));
        const values = copy(2), devsOut = copy(3), grads = copy(5), notes = new Uint32Array(copy(4).buffer);
        /** @type {{kind: string, input: string, message: string}[]} */
        const warnings = [];
        /** @type {{output: string, reason: string}[]} */
        const unavailable = [];
        const results = (pair ? ["value", "derivative"] : ["value"]).map((label, k) => {
          const kind = notes[k] & 0xff, input = names[(notes[k] >>> 8) - 1] ?? "";
          if (kind === 2) { unavailable.push({ output: label, reason: unavailableReason }); return null; }
          /** @type {{kind: string, input: string, message: string}[]} */
          const own = [];
          if (kind === 1) own.push({ kind: "near_limit", input, message: `near_limit: input ${input} is within 2 standard deviations of its limit or a corner` });
          warnings.push(...own);
          return { value: values[k], stdDev: devsOut[k], gradient: Array.from(grads.subarray(k * count, (k + 1) * count)), warnings: own };
        });
        for (const w of warnings) console.warn(w.message);
        return pair ? Object.assign(results, { warnings, unavailable }) : results[0];
      });
    };
    const evaluation = ["legendreP", "chebyshevT", "chebyshevU", "hermiteH", "hermiteHe", "laguerreL", "genLaguerreL", "gegenbauerC", "jacobiP"];
    evaluation.forEach((name, code) => {
      const params = code === 8 ? 2 : code >= 6 ? 1 : 0;
      for (const [ending, operation] of [["", "value"], ["WithDerivative", "value_with_derivative"], ["All", "value_all"]]) {
        /** @param {...number} args */
        r[name + ending] = (...args) => {
          const all = ending === "All", offset = all ? 0 : 1;
          const a = params > 0 ? args[offset] : 0, b = params === 2 ? args[offset + 1] : 0;
          const x = args[offset + params];
          if (all) {
            const count = length(args[params + 1]);
            return buffers([count], [], ([out], copy) => {
              call(operation, code, a, b, x, out, count);
              return copy(0);
            });
          }
          const n = integer(args[0], "n");
          call(operation, code, n, a, b, x);
          return ending ? Array.from(result()) : result()[0];
        };
        if (ending === "All") continue;
        const plain = r[name + ending];
        /** @param {...unknown} args */
        r[name + ending] = (...args) => {
          // Plain path first; only a nonnumeric argument sends the call to the record check.
          for (let i = 1; i < args.length; i++) {
            if (typeof args[i] !== "number" && typeof args[i] === "object" && args[i] !== null) return measured(code, ending !== "", args);
          }
          return /** @type {(...a: unknown[]) => unknown} */ (plain)(...args);
        };
      }
    });
    for (const [name, operation, convert] of /** @type {[string, string, () => unknown][]} */ ([
      ["familyCheck", "family_check", () => undefined],
      ["familySupport", "family_support", () => Array.from(result())],
      ["familyIsSymmetric", "family_is_symmetric", () => result()[0] !== 0],
    ])) r[name] = /** @param {Family} f */ f => { call(operation, ...family(f)); return convert(); };
    /** @param {Family} f @param {number} k */
    r.recurrenceCoefficients = (f, k) => {
      integer(k, "k");
      call("recurrence_coefficients", ...family(f), k);
      const [alpha, beta] = result();
      return { alpha, beta };
    };
    /** @param {Family} f @param {number} count */
    r.recurrenceTable = (f, count) => {
      length(count);
      const args = family(f);
      return buffers([count, count], [], ([a, b], copy) => {
        call("recurrence_table", ...args, a, b, count);
        return { alpha: copy(0), beta: copy(1) };
      });
    };
    ["chebyshevSeries", "legendreSeries"].forEach((name, code) => {
      /** @param {ArrayLike<number>} coeffs @param {number} x */
      r[name] = (coeffs, x) => {
        const n = length(coeffs.length, "coeffs");
        return buffers([n], [[0, coeffs]], ([p]) => { call("series", code, p, n, x); return result()[0]; });
      };
    });
    const rules = ["gaussLegendre", "gaussChebyshevT", "gaussChebyshevU", "gaussLobattoLegendre", "gaussRadauLegendre", "gaussHermite", "gaussHermiteE", "gaussLaguerre", "gaussGenLaguerre", "gaussGegenbauer", "gaussJacobi"];
    rules.forEach((name, code) => {
      /** @param {...number} args */
      r[name] = (...args) => {
        const n = length(args[args.length - 1], "n");
        const a = code >= 8 ? args[0] : 0, b = code === 10 ? args[1] : 0;
        return buffers([n, n, n], [], ([nodes, weights, work], copy) => {
          call("gauss", code, a, b, nodes, weights, work, n);
          return { nodes: copy(0), weights: copy(1) };
        });
      };
    });
    /** @param {ArrayLike<number>} alpha @param {ArrayLike<number>} beta */
    r.gaussFromRecurrence = (alpha, beta) => {
      const n = length(alpha.length, "alpha");
      length(beta.length, "beta");
      equal(n, beta.length, "beta");
      return buffers([n, n, n, n, n], [[0, alpha], [1, beta]], ([a, b, nodes, weights, work], copy) => {
        call("gauss_from_recurrence", a, b, nodes, weights, work, n);
        return { nodes: copy(2), weights: copy(3) };
      });
    };
    ["stieltjes", "lanczos"].forEach((name, code) => {
      /** @param {ArrayLike<number>} nodes @param {ArrayLike<number>} weights @param {number} count */
      r[name] = (nodes, weights, count) => {
        const n = length(nodes.length, "nodes");
        length(weights.length, "weights");
        equal(n, weights.length, "weights");
        length(count);
        return buffers([n, n, count, count, 2 * n], [[0, nodes], [1, weights]], ([xs, ws, a, b, work], copy) => {
          call("discrete", code, xs, ws, n, a, b, count, work);
          return { alpha: copy(2), beta: copy(3) };
        });
      };
    });
    return r;
  };
  return { version: cstring(e.rm_orthopoly_wasm_version()), maxOrder, exports: e, f64: make(Float64Array, ""), f32: make(Float32Array, "_f32") };
}
