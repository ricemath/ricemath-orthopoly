//! Print direct Rust core results for the associated Legendre and Zernike functions as exact-bit replay calls.
//! The inputs are the rows of `tests/fixtures/assoc_legendre.tsv` and `zernike.tsv` and fixed test points.
#[path = "../../tests/common/mod.rs"]
mod common;
use ricemath_orthopoly::{self as rust, Error, Float};
use rust::assoc_legendre as al;
use std::io::Write as _;
type ReplayResult<T> = Result<T, Box<dyn core::error::Error>>;

fn bits<T: Float>(v: T) -> String {
    if v.is_nan() {
        "nan".to_owned()
    } else if T::MANTISSA_DIGITS == 53 {
        format!("{:016x}", v.to_f64().to_bits())
    } else {
        format!("{:08x}", <f32 as Float>::from_f64(v.to_f64()).to_bits())
    }
}
fn scalar<T: Float>(v: T) -> String {
    format!("x{}", bits(v))
}
fn array<T: Float>(v: &[T]) -> String {
    format!(
        "a{}",
        v.iter().map(|&v| bits(v)).collect::<Vec<_>>().join(",")
    )
}
fn pair<T: Float>((a, b): (T, T)) -> String {
    format!("{} {}", scalar(a), scalar(b))
}
fn emit<T: Float>(
    count: &mut usize,
    routine: &str,
    args: impl core::fmt::Display,
    result: Result<String, Error>,
) -> ReplayResult<()> {
    let (status, output) = match result {
        Ok(s) => (0, s),
        Err(e) => (
            match e {
                Error::InvalidInput { .. } => 1,
                Error::OrderTooLarge { .. } => 2,
                Error::LengthMismatch { .. } => 3,
                Error::EmptySlice { .. } => 4,
                Error::NoConvergence { .. } => 5,
                _ => return Err(format!("unmapped error: {e:?}").into()),
            },
            "-".to_owned(),
        ),
    };
    let precision = core::any::type_name::<T>();
    writeln!(
        std::io::stdout().lock(),
        "CALL\t{precision}\t{routine}\t{args}\t{status}\t{output}"
    )?;
    *count += 1;
    Ok(())
}
fn polar<T: Float>(x: T, y: T) -> (T, T) {
    let (a, b) = (x.to_f64(), y.to_f64());
    (T::from_f64(a.hypot(b)), T::from_f64(b.atan2(a)))
}
fn index_text((a, b): (usize, isize)) -> String {
    format!("i{a} i{b}")
}
fn fixture_rows(base: &str, kind: &str) -> ReplayResult<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(format!(
        "{}{base}.tsv",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/")
    ))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|f| f.first().is_some_and(|k| k == kind))
        .collect())
}
fn col(f: &[String], i: usize) -> ReplayResult<&str> {
    Ok(f.get(i).ok_or("short fixture row")?.as_str())
}
type KindFns<T> = (
    fn(usize, usize, T, al::Phase) -> Result<T, Error>,
    fn(usize, usize, T, al::Phase) -> Result<(T, T), Error>,
    fn(usize, T, al::Phase, &mut [T]) -> Result<(), Error>,
);
struct Kind<T: Float> {
    name: &'static str,
    fns: KindFns<T>,
}
fn legendre_kinds<T: Float>() -> [Kind<T>; 3] {
    [
        Kind {
            name: "assoc_legendre_p",
            fns: (
                al::assoc_legendre_p,
                al::assoc_legendre_p_with_dtheta,
                al::assoc_legendre_p_all,
            ),
        },
        Kind {
            name: "assoc_legendre_p_orthonormal",
            fns: (
                al::assoc_legendre_p_orthonormal,
                al::assoc_legendre_p_orthonormal_with_dtheta,
                al::assoc_legendre_p_orthonormal_all,
            ),
        },
        Kind {
            name: "assoc_legendre_p_schmidt",
            fns: (
                al::assoc_legendre_p_schmidt,
                al::assoc_legendre_p_schmidt_with_dtheta,
                al::assoc_legendre_p_schmidt_all,
            ),
        },
    ]
}
fn legendre_row<T: Float>(count: &mut usize, f: &[String], slope: bool) -> ReplayResult<()> {
    let (l, m) = (col(f, 1)?.parse::<usize>()?, col(f, 2)?.parse::<usize>()?);
    let x = T::from_f64(if col(f, 3)? == "pi" {
        core::f64::consts::PI
    } else {
        common::num(col(f, 3)?)
    });
    let cs = al::Phase::CondonShortley;
    for Kind { name, fns } in legendre_kinds::<T>() {
        let (plain, with_slope, _) = fns;
        let args = format!("i{l} i{m} {}", scalar(x));
        if slope {
            emit::<T>(
                count,
                &format!("{name}_with_dtheta"),
                &args,
                with_slope(l, m, x, cs).map(pair),
            )?;
        } else {
            emit::<T>(count, name, &args, plain(l, m, x, cs).map(scalar))?;
            if l <= 3 {
                let omitted = plain(l, m, x, al::Phase::Omitted).map(scalar);
                emit::<T>(count, name, format!("{args} ophase=omitted"), omitted)?;
            }
        }
    }
    if !slope && l <= 12 && m == 0 {
        for Kind { name, fns } in legendre_kinds::<T>() {
            let mut out = vec![T::ZERO; (l + 1) * (l + 2) / 2];
            let result = fns.2(l, x, cs, &mut out);
            emit::<T>(
                count,
                &format!("{name}_all"),
                format!("i{l} {}", scalar(x)),
                result.map(|()| array(&out)),
            )?;
        }
    }
    if !slope && l <= 10 {
        let phi = T::from_f64(0.7 * x.to_f64() + 0.3);
        for sign in [1_isize, -1] {
            let mm = sign * isize::try_from(m)?;
            let args = format!("i{l} i{mm} {} {}", scalar(x), scalar(phi));
            let complex = al::complex_spherical_harmonic(l, mm, x, phi, cs);
            emit::<T>(
                count,
                "complex_spherical_harmonic",
                &args,
                complex.map(pair),
            )?;
            let real = al::real_spherical_harmonic(l, mm, x, phi, cs);
            emit::<T>(count, "real_spherical_harmonic", &args, real.map(scalar))?;
        }
    }
    Ok(())
}
fn replay_assoc_legendre<T: Float>(count: &mut usize) -> ReplayResult<()> {
    for (rows, slope) in [("val", false), ("dth", true)] {
        for f in fixture_rows("assoc_legendre", rows)? {
            legendre_row::<T>(count, &f, slope)?;
        }
    }
    let one = T::ONE;
    emit::<T>(
        count,
        "assoc_legendre_p",
        format!("i2 i3 {}", scalar(one)),
        al::assoc_legendre_p(2, 3, one, al::Phase::CondonShortley).map(scalar),
    )?;
    emit::<T>(
        count,
        "assoc_legendre_p",
        format!("i2 i1 {}", scalar(one + one)),
        al::assoc_legendre_p(2, 1, one + one, al::Phase::CondonShortley).map(scalar),
    )?;
    Ok(())
}
fn replay_zernike<T: Float>(count: &mut usize) -> ReplayResult<()> {
    use rust::zernike as zk;
    let (unit, ortho) = (zk::Normalisation::Unit, zk::Normalisation::Orthonormal);
    for f in fixture_rows("zernike", "rad")? {
        let (n, m) = (col(&f, 1)?.parse::<usize>()?, col(&f, 2)?.parse::<isize>()?);
        let rho = T::from_f64(common::num(col(&f, 3)?));
        let args = format!("i{n} i{m} {}", scalar(rho));
        emit::<T>(
            count,
            "zernike_radial",
            &args,
            zk::zernike_radial(n, m, rho).map(scalar),
        )?;
        emit::<T>(
            count,
            "zernike_radial_with_derivative",
            &args,
            zk::zernike_radial_with_derivative(n, m, rho).map(pair),
        )?;
    }
    for f in fixture_rows("zernike", "xy")? {
        let (n, m) = (col(&f, 1)?.parse::<usize>()?, col(&f, 2)?.parse::<isize>()?);
        let (x, y) = (
            T::from_f64(common::num(col(&f, 3)?)),
            T::from_f64(common::num(col(&f, 4)?)),
        );
        let (rho, theta) = polar(x, y);
        for (norm, option) in [(unit, " onorm=unit"), (ortho, "")] {
            let args = format!("i{n} i{m} {} {}{option}", scalar(x), scalar(y));
            let g = zk::zernike_with_gradient(n, m, x, y, norm);
            emit::<T>(
                count,
                "zernike_with_gradient",
                &args,
                g.map(|(a, b, c)| format!("{} {} {}", scalar(a), scalar(b), scalar(c))),
            )?;
            let args = format!("i{n} i{m} {} {}{option}", scalar(rho), scalar(theta));
            emit::<T>(
                count,
                "zernike",
                &args,
                zk::zernike(n, m, rho, theta, norm).map(scalar),
            )?;
        }
    }
    zernike_coeff_cases::<T>(count)?;
    zernike_index_cases::<T>(count)
}
fn zernike_coeff_cases<T: Float>(count: &mut usize) -> ReplayResult<()> {
    use rust::zernike as zk;
    let (unit, ortho) = (zk::Normalisation::Unit, zk::Normalisation::Orthonormal);
    let points = [(0.3, 0.4), (-0.5, 0.2), (0.0, 0.0), (0.9, 0.1), (0.6, -0.7)];
    for (order, ord_name) in [(zk::IndexOrder::Osa, "osa"), (zk::IndexOrder::Noll, "noll")] {
        for (norm, norm_name) in [(unit, "unit"), (ortho, "orthonormal")] {
            let option = format!("oorder={ord_name};norm={norm_name}");
            for ncoeffs in [1_usize, 3, 6, 10, 15] {
                let coeffs: Vec<T> = (0..ncoeffs)
                    .map(|i| {
                        T::from_f64(
                            f64::from(u32::try_from((i * 7) % 11).unwrap_or(0)) / 4.0 - 1.25,
                        )
                    })
                    .collect();
                let tail = option.clone();
                emit::<T>(
                    count,
                    "zernike_rms",
                    format!("{} {tail}", array(&coeffs)),
                    zk::zernike_rms(&coeffs, order, norm).map(scalar),
                )?;
                emit::<T>(
                    count,
                    "zernike_rms_total",
                    format!("{} {tail}", array(&coeffs)),
                    zk::zernike_rms_total(&coeffs, order, norm).map(scalar),
                )?;
                for (px, py) in points {
                    let (x, y) = (T::from_f64(px), T::from_f64(py));
                    let args = format!(
                        "{} {} {} {tail}",
                        array(&coeffs),
                        scalar(polar(x, y).0),
                        scalar(polar(x, y).1)
                    );
                    emit::<T>(
                        count,
                        "zernike_wavefront",
                        args,
                        zk::zernike_wavefront(&coeffs, order, norm, polar(x, y).0, polar(x, y).1)
                            .map(scalar),
                    )?;
                    let args = format!("{} {} {} {tail}", array(&coeffs), scalar(x), scalar(y));
                    let g = zk::zernike_wavefront_with_gradient(&coeffs, order, norm, x, y);
                    emit::<T>(
                        count,
                        "zernike_wavefront_with_gradient",
                        args,
                        g.map(|(a, b, c)| format!("{} {} {}", scalar(a), scalar(b), scalar(c))),
                    )?;
                }
                let (mut xs, mut ys, mut values) = (Vec::new(), Vec::new(), Vec::new());
                for i in 0..12 {
                    for j in 0..12 {
                        let (px, py) = ((f64::from(i) - 5.5) / 6.0, (f64::from(j) - 5.5) / 6.0);
                        if px.hypot(py) <= 0.97 {
                            let (x, y) = (T::from_f64(px), T::from_f64(py));
                            values.push(
                                zk::zernike_wavefront_with_gradient(&coeffs, order, norm, x, y)?.0,
                            );
                            xs.push(x);
                            ys.push(y);
                        }
                    }
                }
                let mut fitted = vec![T::ZERO; ncoeffs];
                let mut work = vec![T::ZERO; zk::zernike_fit_work_len(ncoeffs)];
                let result =
                    zk::zernike_fit(order, norm, &xs, &ys, &values, &mut fitted, &mut work);
                let args = format!(
                    "{} {} {} i{ncoeffs} {tail}",
                    array(&xs),
                    array(&ys),
                    array(&values)
                );
                emit::<T>(count, "zernike_fit", args, result.map(|()| array(&fitted)))?;
            }
        }
    }
    Ok(())
}
fn zernike_index_cases<T: Float>(count: &mut usize) -> ReplayResult<()> {
    use rust::zernike as zk;
    let ortho = zk::Normalisation::Orthonormal;
    emit::<T>(
        count,
        "zernike_rms",
        "a ".trim_end(),
        zk::zernike_rms::<T>(&[], zk::IndexOrder::Osa, ortho).map(scalar),
    )?;
    for ncoeffs in [0_usize, 1, 6, 28] {
        emit::<T>(
            count,
            "zernike_fit_work_len",
            format!("i{ncoeffs}"),
            Ok(format!("i{}", zk::zernike_fit_work_len(ncoeffs))),
        )?;
    }
    for j in 0..40_usize {
        emit::<T>(
            count,
            "zernike_osa_to_nm",
            format!("i{j}"),
            zk::osa_to_nm(j).map(|(n, m)| index_text((n, m))),
        )?;
        emit::<T>(
            count,
            "zernike_noll_to_nm",
            format!("i{}", j + 1),
            zk::noll_to_nm(j + 1).map(index_text),
        )?;
    }
    emit::<T>(
        count,
        "zernike_noll_to_nm",
        "i0",
        zk::noll_to_nm(0).map(index_text),
    )?;
    for n in 0..8_usize {
        for m in -9..=9_isize {
            emit::<T>(
                count,
                "zernike_nm_to_osa",
                format!("i{n} i{m}"),
                zk::nm_to_osa(n, m).map(|j| format!("i{j}")),
            )?;
            emit::<T>(
                count,
                "zernike_nm_to_noll",
                format!("i{n} i{m}"),
                zk::nm_to_noll(n, m).map(|j| format!("i{j}")),
            )?;
        }
    }
    emit::<T>(
        count,
        "zernike_radial",
        format!("i2 i0 {}", scalar(T::from_f64(1.5))),
        zk::zernike_radial(2, 0, T::from_f64(1.5)).map(scalar),
    )?;
    emit::<T>(
        count,
        "zernike_radial",
        "i1 i0 x0000000000000000",
        zk::zernike_radial(1, 0, T::ZERO).map(scalar),
    )?;
    Ok(())
}
fn replay<T: Float>(count: &mut usize) -> ReplayResult<()> {
    replay_assoc_legendre::<T>(count)?;
    replay_zernike::<T>(count)
}
fn main() -> ReplayResult<()> {
    let mut count = 0;
    replay::<f64>(&mut count)?;
    replay::<f32>(&mut count)?;
    writeln!(std::io::stdout().lock(), "END\t{count}")?;
    Ok(())
}
