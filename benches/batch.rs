//! Reproducible batch timings; `legendre_series_batch` is documented but not in this problem set.
use core::hint::black_box;
use ricemath_orthopoly::{
    Family, Float,
    batch::{batch_kernel, chebyshev_series_batch, eval_batch},
    chebyshev_series, jacobi_p, legendre_p,
};
use std::{env, fs, io::Write, process::Command, time::Instant};

type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
const OVERRIDE: &str = "RICEMATH_ORTHOPOLY_BATCH_KERNEL";
const RERUN: &str = "cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const SCALAR_RERUN: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| routine | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";
const ROUTINES: [&str; 3] = ["Legendre", "Jacobi", "Chebyshev series"];

#[derive(Default)]
struct Options {
    quick: bool,
    child: bool,
    write: Option<String>,
    note: String,
}
impl Options {
    fn parse() -> Result<Self> {
        let mut options = Self::default();
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--quick" => options.quick = true,
                "--child" => options.child = true,
                "--write" => options.write = Some(args.next().ok_or("--write needs a path")?),
                "--note" => options.note = args.next().ok_or("--note needs text")?,
                // Cargo can supply this flag to a harness-free benchmark.
                "--bench" => (),
                _ => return Err(format!("unknown argument: {arg}").into()),
            }
        }
        Ok(options)
    }
    fn lanes(&self) -> [u32; 2] {
        if self.quick {
            [100, 1000]
        } else {
            [1000, 100_000]
        }
    }
    fn runs(&self) -> usize {
        if self.quick { 3 } else { 7 }
    }
}

fn scalar<T: Float>(routine: usize, coeffs: &[T], xs: &[T], out: &mut [T]) -> Result<()> {
    for (&x, slot) in xs.iter().zip(out) {
        *slot = match routine {
            0 => legendre_p(50, x)?,
            1 => jacobi_p(50, T::HALF, -T::HALF, x)?,
            _ => chebyshev_series(coeffs, x)?,
        };
    }
    Ok(())
}

fn batch<T: Float>(routine: usize, coeffs: &[T], xs: &[T], out: &mut [T]) -> Result<()> {
    match routine {
        0 => eval_batch(Family::Legendre, 50, xs, out)?,
        1 => eval_batch(
            Family::Jacobi {
                alpha: T::HALF,
                beta: -T::HALF,
            },
            50,
            xs,
            out,
        )?,
        _ => chebyshev_series_batch(coeffs, xs, out)?,
    }
    Ok(())
}

fn measure<T: Float>(routine: usize, lanes: u32, options: &Options) -> Result<f64> {
    let xs: Vec<T> = (0..lanes)
        .map(|k| T::from_f64(-1.0 + 2.0 * f64::from(k) / f64::from(lanes)))
        .collect();
    let coeffs: Vec<T> = (0..64).map(|j| T::ONE / T::from_usize(j + 1)).collect();
    let mut expected = vec![T::ZERO; xs.len()];
    let mut out = expected.clone();
    scalar(routine, &coeffs, &xs, &mut expected)?;
    let run = if options.child {
        batch::<T>
    } else {
        scalar::<T>
    };
    run(routine, &coeffs, &xs, &mut out)?;
    for (lane, (actual, reference)) in out.iter().zip(&expected).enumerate() {
        // Conversion to f64 is exact and injective for finite f32, including signed zero.
        if actual.to_f64().to_bits() != reference.to_f64().to_bits() {
            return Err(format!(
                "{} {}: bit mismatch at lane {lane}",
                ROUTINES.get(routine).ok_or("routine")?,
                core::any::type_name::<T>()
            )
            .into());
        }
    }
    let mut times = Vec::with_capacity(options.runs());
    for _ in 0..options.runs() {
        let start = Instant::now();
        run(
            routine,
            black_box(&coeffs),
            black_box(&xs),
            black_box(&mut out),
        )?;
        black_box(&out);
        times.push(start.elapsed().as_secs_f64() * 1.0e9 / f64::from(lanes));
    }
    times.sort_by(f64::total_cmp);
    Ok(*times.get(times.len() / 2).ok_or("no timings")?)
}

fn suite(options: &Options) -> Result<Vec<f64>> {
    let mut values = Vec::new();
    for routine in 0..ROUTINES.len() {
        for single in [false, true] {
            for lanes in options.lanes() {
                values.push(if single {
                    measure::<f32>(routine, lanes, options)?
                } else {
                    measure::<f64>(routine, lanes, options)?
                });
            }
        }
    }
    Ok(values)
}

fn child(options: &Options, force_scalar: bool) -> Result<(String, Vec<f64>)> {
    let mut command = Command::new(env::current_exe()?);
    command.arg("--child");
    if options.quick {
        command.arg("--quick");
    }
    if force_scalar {
        command.env(OVERRIDE, "scalar");
    } else {
        command.env_remove(OVERRIDE);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "benchmark child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let stdout = String::from_utf8(output.stdout)?;
    let mut lines = stdout.lines();
    let kernel = lines.next().ok_or("missing child kernel")?.to_owned();
    let values = lines
        .map(str::parse)
        .collect::<core::result::Result<Vec<f64>, _>>()?;
    if values.len() != 12 || values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err("invalid child timings".into());
    }
    Ok((kernel, values))
}

fn features() -> String {
    let mut features = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            features.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            features.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        features.push("neon");
    }
    if features.is_empty() {
        features.push("none");
    }
    features.join(", ")
}

fn document(options: &Options) -> Result<String> {
    let scalar_loop = suite(options)?;
    let (scalar_kernel, scalar_batch) = child(options, true)?;
    let (simd_kernel, simd_batch) = child(options, false)?;
    let mut doc = Vec::new();
    writeln!(
        doc,
        "# Benchmarks of the batch API\n\nSIMD timings require the opt-in `simd` feature; without it the benchmark reports `scalar`.\n\nRerun with:\n\n```sh\n{RERUN}\n```\n\nFor scalar-only timings, run without the feature:\n\n```sh\n{SCALAR_RERUN}\n```\n"
    )?;
    writeln!(
        doc,
        "Points: `x_k = -1 + 2 * k / lanes` for `0 <= k < lanes`. Legendre and Jacobi (`alpha = 0.5`, `beta = -0.5`) use `eval_batch`, order 50. Chebyshev uses `chebyshev_series_batch`, 64 coefficients `c_j = 1 / (j + 1)`."
    )?;
    writeln!(
        doc,
        "\nFor f64 and f32, each row reports the median of {} runs in nanoseconds per lane. The three ways are the scalar loop (`legendre_p`, `jacobi_p`, or `chebyshev_series` per point), batch with the scalar kernel, and batch with the SIMD kernel. Allocations and bit checks precede timing; inputs and outputs pass through `black_box`. Each batch way runs in a fresh child process because kernel selection is cached. The scalar child sets `{OVERRIDE}=scalar` (kernel: {scalar_kernel}); the SIMD child removes the override. Without the `simd` feature, or on a target without SIMD, the kernel reports `scalar`.",
        options.runs()
    )?;
    writeln!(
        doc,
        "\nMachine: {}, {} logical CPUs, features: {}, kernel: {simd_kernel}, {}\n",
        env::consts::ARCH,
        std::thread::available_parallelism()?,
        features(),
        options.note
    )?;
    writeln!(
        doc,
        "SIMD speed-up is batch scalar kernel time divided by batch SIMD kernel time.\n\n{HEADER}\n|---|---|---|---|---|---|---|"
    )?;
    let mut slower = Vec::new();
    let mut times = scalar_loop.iter().zip(&scalar_batch).zip(&simd_batch);
    for routine in ROUTINES {
        for ty in ["f64", "f32"] {
            for lanes in options.lanes() {
                let ((scalar, batch), simd) = times.next().ok_or("missing measurement")?;
                writeln!(
                    doc,
                    "| {routine} | {ty} | {lanes} | {scalar:.3} | {batch:.3} | {simd:.3} | {:.3} |",
                    batch / simd
                )?;
                if simd > batch {
                    slower.push(format!("{routine} {ty}, {lanes} lanes"));
                }
            }
        }
    }
    if !slower.is_empty() {
        writeln!(
            doc,
            "\nThe SIMD kernel is slower than the scalar kernel for: {}.",
            slower.join("; ")
        )?;
    }
    writeln!(
        doc,
        "\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar routine bit for bit on every target. Before timing each way, the harness checks every lane against the scalar loop and exits with the lane index on a mismatch."
    )?;
    Ok(String::from_utf8(doc)?)
}

fn main() -> Result<()> {
    let options = Options::parse()?;
    let mut stdout = std::io::stdout().lock();
    if options.child {
        writeln!(stdout, "{}", batch_kernel())?;
        for value in suite(&options)? {
            writeln!(stdout, "{value}")?;
        }
    } else {
        let doc = document(&options)?;
        if let Some(path) = &options.write {
            fs::write(path, &doc)?;
        }
        writeln!(stdout, "{doc}")?;
    }
    Ok(())
}
