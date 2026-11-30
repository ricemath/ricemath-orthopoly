//! Checks of the fixture files themselves: each file of a pair holds the same functions, every
//! routine of the plan has rows, and the tolerance factors have their floors.

mod common;

use common::Table;

fn names<T: ricemath_orthopoly::Float>(base: &str, column: &str) -> Vec<String> {
    let t = Table::read::<T>(base);
    let c = t.col(column);
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_of_each_pair_hold_the_plan() {
    let plan: [(&str, &str, &[&str]); 6] = [
        (
            "eval",
            "function",
            &[
                "chebyshev_t",
                "chebyshev_u",
                "gegenbauer_c",
                "gen_laguerre_l",
                "hermite_h",
                "hermite_he",
                "jacobi_p",
                "laguerre_l",
                "legendre_p",
            ],
        ),
        (
            "recurrence",
            "family",
            &[
                "chebyshev_t",
                "chebyshev_u",
                "gegenbauer",
                "hermite_h",
                "hermite_he",
                "jacobi",
                "laguerre",
                "legendre",
            ],
        ),
        (
            "gauss",
            "rule",
            &[
                "gauss_chebyshev_t",
                "gauss_chebyshev_u",
                "gauss_gegenbauer",
                "gauss_gen_laguerre",
                "gauss_hermite",
                "gauss_hermite_e",
                "gauss_jacobi",
                "gauss_laguerre",
                "gauss_legendre",
                "gauss_lobatto_legendre",
                "gauss_radau_legendre",
            ],
        ),
        (
            "moments",
            "rule",
            &[
                "gauss_chebyshev_t",
                "gauss_chebyshev_u",
                "gauss_gegenbauer",
                "gauss_gen_laguerre",
                "gauss_hermite",
                "gauss_hermite_e",
                "gauss_jacobi",
                "gauss_laguerre",
                "gauss_legendre",
                "gauss_lobatto_legendre",
                "gauss_radau_legendre",
            ],
        ),
        ("discrete", "method", &["lanczos", "stieltjes"]),
        (
            "series",
            "function",
            &["chebyshev_series", "legendre_series"],
        ),
    ];
    for (base, column, want) in plan {
        assert_eq!(names::<f64>(base, column), want, "{base}.tsv");
        assert_eq!(names::<f32>(base, column), want, "{base}_f32.tsv");
    }
}

#[test]
fn tolerance_factors_have_their_floors() {
    for (base, column, floor) in [
        ("eval", "k", 32.0),
        ("recurrence", "k_tol", 16.0),
        ("series", "k", 16.0),
    ] {
        let t = Table::read::<f64>(base);
        let c = t.col(column);
        assert!(
            t.rows.iter().all(|r| common::num(&r[c]) >= floor),
            "{base}.tsv"
        );
    }
    let t = Table::read::<f32>("gauss");
    let (kx, kw) = (t.col("kx"), t.col("kw"));
    assert!(
        t.rows
            .iter()
            .all(|r| common::num(&r[kx]) >= 32.0 && common::num(&r[kw]) >= 32.0)
    );
}
