// @generated number-form sections: tools/gen_wasm_number_forms.py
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
  /** @param {number} n @param {string} name */
  const signed = (n, name) => {
    if (!Number.isInteger(n) || n < -2147483648 || n > 2147483647) fail(1, name, "must be an i32 integer");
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
    /**
     * Propagate measured family parameters (a, b) through the recurrence coefficients (independent inputs).
     * @param {Record<string, unknown>} f @param {number} k
     */
    const measuredRecurrence = (f, k) => {
      const code = familyNames.indexOf(/** @type {string} */ (f.name));
      if (code < 0) fail(9);
      const names = code === 7 ? ["alpha", "beta"] : code === 6 ? ["lambda"] : code === 5 ? ["alpha"] : [];
      const pair = [0, 1].map(i => (names[i] === undefined ? [0, 0] : measuredInput(f[names[i]], names[i])));
      const vals = pair.map(p => p[0]), devs = pair.map(p => p[1]);
      return buffers([2, 2, 2, 2, 2, 4], [[0, vals], [1, devs]], ([pv, ps, ov, os, on, og], copy) => {
        check(e[`rm_orthopoly_wasm_recurrence_propagate${suffix}`](code, k, pv, ps, 0, ov, os, on, og));
        const values = copy(2), devsOut = copy(3), grads = copy(5), notes = new Uint32Array(copy(4).buffer);
        const out = [0, 1].map(j => {
          const kind = notes[j] & 0xff, input = names[(notes[j] >>> 8) - 1] ?? "";
          if (kind === 2) return null;
          /** @type {{kind: string, input: string, message: string}[]} */
          const own = [];
          if (kind === 1) own.push({ kind: "near_limit", input, message: `near_limit: input ${input} is within 2 standard deviations of its limit or a corner` });
          for (const w of own) console.warn(w.message);
          return { value: values[j], stdDev: devsOut[j], gradient: Array.from(grads.subarray(j * 2, j * 2 + 2)), warnings: own };
        });
        return { alpha: out[0], beta: out[1] };
      });
    };
    /** @param {Family} f @param {number} k */
    r.recurrenceCoefficients = (f, k) => {
      integer(k, "k");
      const raw = /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (f));
      if (["lambda", "alpha", "beta"].some(key => typeof raw?.[key] === "object" && raw[key] !== null)) {
        return measuredRecurrence(raw, k);
      }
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
    // Associated Legendre functions, spherical harmonics and Zernike polynomials.
    const phases = { condonShortley: 0, omitted: 1 }, norms = { unit: 0, orthonormal: 1 }, orders = { osa: 0, noll: 1 };
    /** Translate one named option to its C code; the default is used when the option is absent.
     * @param {Record<string, number>} table @param {{[key: string]: unknown} | undefined} options @param {string} key @param {string} fallback */
    const option = (table, options, key, fallback) => {
      const v = options?.[key] ?? fallback;
      if (typeof v !== "string" || !Object.hasOwn(table, v)) fail(1, key, `must be one of ${Object.keys(table).join(", ")}`);
      return table[/** @type {string} */ (v)];
    };
    /** Run one call with an output array of `count` items; return a copy of the array.
     * @param {number} count @param {(out: number) => void} action */
    const output = (count, action) => buffers([count], [], ([out], copy) => { action(out); return copy(0); });
    ["assocLegendreP", "assocLegendrePOrthonormal", "assocLegendrePSchmidt"].forEach((name, kind) => {
      /** @param {number} l @param {number} m @param {number} x @param {{phase?: string}} [o] */
      r[name] = (l, m, x, o) => {
        const ph = option(phases, o, "phase", "condonShortley");
        return output(1, out => call("assoc", kind, integer(l, "l"), integer(m, "m"), x, ph, out))[0];
      };
      /** @param {number} l @param {number} m @param {number} theta @param {{phase?: string}} [o] */
      r[name + "WithDtheta"] = (l, m, theta, o) => {
        const ph = option(phases, o, "phase", "condonShortley");
        const [value, dtheta] = output(2, out => call("assoc_dtheta", kind, integer(l, "l"), integer(m, "m"), theta, ph, out));
        return { value, dtheta };
      };
      /** @param {number} lmax @param {number} x @param {{phase?: string}} [o] */
      r[name + "All"] = (lmax, x, o) => {
        const ph = option(phases, o, "phase", "condonShortley");
        integer(lmax, "lmax");
        if (lmax > maxOrder) fail(2, "lmax", "", lmax, maxOrder);
        const count = (lmax + 1) * (lmax + 2) / 2;
        return output(count, out => call("assoc_all", kind, lmax, x, ph, out, count));
      };
    });
    /** @param {number} l @param {number} m @param {number} theta @param {number} phi @param {{phase?: string}} [o] */
    r.complexSphericalHarmonic = (l, m, theta, phi, o) => {
      const ph = option(phases, o, "phase", "condonShortley");
      const [re, im] = output(2, out => call("harmonic", 0, integer(l, "l"), signed(m, "m"), theta, phi, ph, out));
      return { re, im };
    };
    /** @param {number} l @param {number} m @param {number} theta @param {number} phi @param {{phase?: string}} [o] */
    r.realSphericalHarmonic = (l, m, theta, phi, o) => {
      const ph = option(phases, o, "phase", "condonShortley");
      return output(1, out => call("harmonic", 1, integer(l, "l"), signed(m, "m"), theta, phi, ph, out))[0];
    };
    /** @param {number} n @param {number} m @param {number} rho */
    r.zernikeRadial = (n, m, rho) => output(1, out => call("zernike_radial", 0, integer(n, "n"), signed(m, "m"), rho, out))[0];
    /** @param {number} n @param {number} m @param {number} rho */
    r.zernikeRadialWithDerivative = (n, m, rho) => {
      const [value, derivative] = output(2, out => call("zernike_radial", 1, integer(n, "n"), signed(m, "m"), rho, out));
      return { value, derivative };
    };
    /** @param {number} n @param {number} m @param {number} rho @param {number} theta @param {{norm?: string}} [o] */
    r.zernike = (n, m, rho, theta, o) => {
      const nm = option(norms, o, "norm", "orthonormal");
      return output(1, out => call("zernike", integer(n, "n"), signed(m, "m"), rho, theta, nm, out))[0];
    };
    /** @param {number} n @param {number} m @param {number} x @param {number} y @param {{norm?: string}} [o] */
    r.zernikeWithGradient = (n, m, x, y, o) => {
      const nm = option(norms, o, "norm", "orthonormal");
      const [value, dx, dy] = output(3, out => call("zernike_gradient", integer(n, "n"), signed(m, "m"), x, y, nm, out));
      return { value, dx, dy };
    };
    /** @param {ArrayLike<number>} coeffs @param {number} gradient @param {number} a @param {number} b @param {{order?: string, norm?: string}} [o] */
    const wavefront = (coeffs, gradient, a, b, o) => {
      const od = option(orders, o, "order", "osa"), nm = option(norms, o, "norm", "orthonormal");
      const n = integer(coeffs.length, "coeffs");
      return buffers([n, 3], [[0, coeffs]], ([p, out], copy) => {
        call("zernike_wavefront", p, n, od, nm, a, b, out, gradient);
        return copy(1);
      });
    };
    /** @param {ArrayLike<number>} coeffs @param {number} rho @param {number} theta @param {{order?: string, norm?: string}} [o] */
    r.zernikeWavefront = (coeffs, rho, theta, o) => wavefront(coeffs, 0, rho, theta, o)[0];
    /** @param {ArrayLike<number>} coeffs @param {number} x @param {number} y @param {{order?: string, norm?: string}} [o] */
    r.zernikeWavefrontWithGradient = (coeffs, x, y, o) => {
      const [value, dx, dy] = wavefront(coeffs, 1, x, y, o);
      return { value, dx, dy };
    };
    /** @param {number} ncoeffs */
    r.zernikeFitWorkLen = ncoeffs => e.rm_orthopoly_wasm_zernike_fit_work_len(integer(ncoeffs, "ncoeffs"));
    /** @param {ArrayLike<number>} xs @param {ArrayLike<number>} ys @param {ArrayLike<number>} values @param {number} ncoeffs @param {{order?: string, norm?: string}} [o] */
    r.zernikeFit = (xs, ys, values, ncoeffs, o) => {
      const od = option(orders, o, "order", "osa"), nm = option(norms, o, "norm", "orthonormal");
      const n = integer(xs.length, "xs");
      equal(n, ys.length, "ys");
      equal(n, values.length, "values");
      integer(ncoeffs, "ncoeffs");
      const work = integer(e.rm_orthopoly_wasm_zernike_fit_work_len(integer(ncoeffs, "ncoeffs")), "work");
      return buffers([n, n, n, ncoeffs, work], [[0, xs], [1, ys], [2, values]], ([px, py, pv, pc, pw], copy) => {
        call("zernike_fit", od, nm, px, py, pv, n, pc, ncoeffs, pw, work);
        return copy(3);
      });
    };
    /** @type {[string, number][]} */ ([["zernikeRms", 0], ["zernikeRmsTotal", 1]]).forEach(([name, total]) => {
      /** @param {ArrayLike<number>} coeffs @param {{order?: string, norm?: string}} [o] */
      r[name] = (coeffs, o) => {
        const od = option(orders, o, "order", "osa"), nm = option(norms, o, "norm", "orthonormal");
        const n = integer(coeffs.length, "coeffs");
        return buffers([n, 1], [[0, coeffs]], ([p, out], copy) => {
          call("zernike_rms", total, p, n, od, nm, out);
          return copy(1)[0];
        });
      };
    });
    return r;
  };
  /** @param {number} kind @param {number} a @param {number} b @param {string} aName @param {string} bName */
  const indexMap = (kind, a, b, aName, bName) => {
    integer(a, aName);
    if (kind >= 2) signed(b, bName);
    const ptr = e.rm_orthopoly_wasm_alloc(16);
    if (ptr === 0) throw new RangeError("out of memory");
    try {
      check(e.rm_orthopoly_wasm_zernike_index(kind, a, kind >= 2 ? b : 0, ptr));
      const out = new Float64Array(e.memory.buffer, ptr, 2);
      return kind < 2 ? { n: out[0], m: out[1] } : out[0];
    } finally { e.rm_orthopoly_wasm_free(ptr, 16); }
  };
  /** @param {RoutineRegistry} r */
  const addIndexMaps = r => {
    /** @param {number} j */ r.zernikeOsaToNm = j => indexMap(0, j, 0, "j", "");
    /** @param {number} j */ r.zernikeNollToNm = j => indexMap(1, j, 0, "j", "");
    /** @param {number} n @param {number} m */ r.zernikeNmToOsa = (n, m) => indexMap(2, n, m, "n", "m");
    /** @param {number} n @param {number} m */ r.zernikeNmToNoll = (n, m) => indexMap(3, n, m, "n", "m");
    return r;
  };
  const wide = addIndexMaps(make(Float64Array, ""));
  return { version: cstring(e.rm_orthopoly_wasm_version()), maxOrder, exports: e, f64: addNumberForms(wide, wide), f32: addNumberForms(addIndexMaps(make(Float32Array, "_f32")), wide) };
}

// BEGIN GENERATED NUMBER FORMS
// @generated by tools/gen_wasm_number_forms.py; do not edit this section.
/** Install the table's forms; conversion storage belongs to JavaScript.
 * @param {RoutineRegistry} target @param {RoutineRegistry} wide */
function addNumberForms(target, wide) {
  /** @param {string} name @returns {never} */
  const invalid = name => {
    throw new OrthopolyError(1, "invalid_input", name, "invalid number form input or result");
  };
  /** @param {unknown} x @returns {number} */
  const single = x => {
    if (typeof x !== "number" || !Number.isFinite(x)) return invalid("f32");
    const y = Math.fround(x);
    if (!Number.isFinite(y)) return invalid("f32");
    return y;
  };
  /** @param {unknown} x @returns {bigint} */
  const whole = x => {
    if (typeof x !== "bigint" || x < -(1n << 63n) || x >= (1n << 63n)) return invalid("integer");
    return x;
  };
  /** Round an i64 ratio once, with ties to even; operands never pass through Number.
   * @param {unknown} x @returns {number} */
  const ratio = x => {
    if (typeof x === "bigint") {
      const n = whole(x), y = Number(n);
      if (BigInt(y) !== n) return invalid("integer");
      return y;
    }
    if (typeof x !== "object" || x === null || !("num" in x) || !("den" in x)) {
      return invalid("ratio");
    }
    let n = whole(x.num), d = whole(x.den);
    if (d === 0n) return invalid("den");
    const sign = (n < 0n) !== (d < 0n) ? -1 : 1;
    if (n < 0n) n = -n;
    if (d < 0n) d = -d;
    if (n === 0n) return 0;
    let exponent = n.toString(2).length - d.toString(2).length;
    if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
    const shift = 52 - exponent;
    if (shift >= 0) n <<= BigInt(shift); else d <<= BigInt(-shift);
    let bits = n / d;
    const rest = n % d;
    if (2n * rest > d || (2n * rest === d && bits % 2n !== 0n)) bits++;
    return sign * Number(bits) * 2 ** (exponent - 52);
  };
  /** @param {unknown} value @param {(v: unknown) => number} convert @returns {unknown} */
  const numeric = (value, convert) => {
    if (Array.isArray(value) || ArrayBuffer.isView(value) ||
        (typeof value === "object" && value !== null && "length" in value)) {
      return Array.from(/** @type {ArrayLike<unknown>} */ (value), convert);
    }
    if (typeof value === "object" && value !== null && !("num" in value)) {
      return Object.fromEntries(Object.entries(value).map(
        ([key, v]) => [key, key === "name" ? v : convert(v)]));
    }
    return convert(value);
  };
  /** @param {unknown} value @returns {unknown} */
  const output = value => {
    if (typeof value === "number") return single(value);
    if (ArrayBuffer.isView(value)) {
      const values = /** @type {ArrayLike<number>} */ (/** @type {unknown} */ (value));
      return Float32Array.from(values, single);
    }
    if (Array.isArray(value)) return value.map(output);
    if (value && typeof value === "object") {
      return Object.fromEntries(Object.entries(value).map(([key, v]) => [key, output(v)]));
    }
    return value;
  };
  /** @param {string} name @param {number[]} positions
   * @param {boolean} hasSingle @param {boolean} hasRatio */
  const install = (name, positions, hasSingle, hasRatio) => {
    const forms = /** @type {[string, (x: unknown) => number][]} */ (
      [["F32", single], ["Ratio", ratio]]);
    for (const [ending, convert] of forms) {
      if (ending === "F32" ? !hasSingle : !hasRatio) continue;
      /** @param {...unknown} args */
      target[name + ending] = (...args) => {
        const converted = args.map((arg, i) => positions.includes(i) ? numeric(arg, convert) : arg);
        const result = /** @type {(...args: unknown[]) => unknown} */ (wide[name])(...converted);
        return ending === "F32" ? output(result) : result;
      };
    }
  };
  install("assocLegendreP", [2], true, true);
  install("assocLegendrePOrthonormal", [2], true, true);
  install("assocLegendrePSchmidt", [2], true, true);
  install("assocLegendrePWithDtheta", [2], true, true);
  install("assocLegendrePOrthonormalWithDtheta", [2], true, true);
  install("assocLegendrePSchmidtWithDtheta", [2], true, true);
  install("assocLegendrePAll", [1], true, false);
  install("assocLegendrePOrthonormalAll", [1], true, false);
  install("assocLegendrePSchmidtAll", [1], true, false);
  install("complexSphericalHarmonic", [2, 3], true, true);
  install("realSphericalHarmonic", [2, 3], true, true);
  install("chebyshevT", [1], true, true);
  install("chebyshevTWithDerivative", [1], true, true);
  install("chebyshevTAll", [0], true, false);
  install("chebyshevU", [1], true, true);
  install("chebyshevUWithDerivative", [1], true, true);
  install("chebyshevUAll", [0], true, false);
  install("stieltjes", [0, 1], true, false);
  install("lanczos", [0, 1], true, false);
  install("gaussChebyshevT", [], true, false);
  install("gaussChebyshevU", [], true, false);
  install("gaussHermite", [], true, false);
  install("gaussHermiteE", [], true, false);
  install("gaussLaguerre", [], true, false);
  install("gaussGenLaguerre", [0], true, false);
  install("gaussGegenbauer", [0], true, false);
  install("gaussJacobi", [0, 1], true, false);
  install("gaussLegendre", [], true, false);
  install("gaussLobattoLegendre", [], true, false);
  install("gaussRadauLegendre", [], true, false);
  install("gegenbauerC", [1, 2], true, true);
  install("gegenbauerCWithDerivative", [1, 2], true, true);
  install("gegenbauerCAll", [0, 1], true, false);
  install("gaussFromRecurrence", [0, 1], true, false);
  install("hermiteH", [1], true, true);
  install("hermiteHWithDerivative", [1], true, true);
  install("hermiteHAll", [0], true, false);
  install("hermiteHe", [1], true, true);
  install("hermiteHeWithDerivative", [1], true, true);
  install("hermiteHeAll", [0], true, false);
  install("jacobiP", [1, 2, 3], true, true);
  install("jacobiPWithDerivative", [1, 2, 3], true, true);
  install("jacobiPAll", [0, 1, 2], true, false);
  install("laguerreL", [1], true, true);
  install("laguerreLWithDerivative", [1], true, true);
  install("laguerreLAll", [0], true, false);
  install("genLaguerreL", [1, 2], true, true);
  install("genLaguerreLWithDerivative", [1, 2], true, true);
  install("genLaguerreLAll", [0, 1], true, false);
  install("legendreP", [1], true, true);
  install("legendrePWithDerivative", [1], true, true);
  install("legendrePAll", [0], true, false);
  install("recurrenceCoefficients", [0], true, false);
  install("recurrenceTable", [0], true, false);
  install("chebyshevSeries", [0, 1], true, true);
  install("legendreSeries", [0, 1], true, true);
  install("zernikeRadial", [2], true, true);
  install("zernikeRadialWithDerivative", [2], true, true);
  install("zernike", [2, 3], true, true);
  install("zernikeWithGradient", [2, 3], true, true);
  install("zernikeWavefront", [0, 1, 2], true, true);
  install("zernikeWavefrontWithGradient", [0, 1, 2], true, true);
  install("zernikeFit", [0, 1, 2], true, false);
  install("zernikeRms", [0], true, true);
  install("zernikeRmsTotal", [0], true, true);
  return target;
}
// END GENERATED NUMBER FORMS
