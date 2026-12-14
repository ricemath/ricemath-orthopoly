//! tmp

/// Tested copies of the README examples. Each copy has the same lines as its README block.
/// `println!` writes to a buffer that the test compares with the printed result in the README.
mod readme_examples {
    use std::cell::RefCell;

    thread_local! {
        static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
    }

    pub(crate) fn push_line(line: &str) {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(line);
            printed.push('\n');
        });
    }

    macro_rules! println {
        ($($arg:tt)*) => {
            crate::readme_examples::push_line(&format!($($arg)*))
        };
    }

    pub(crate) fn take_printed() -> String {
        PRINTED.with(|printed| std::mem::take(&mut *printed.borrow_mut()))
    }

    pub(crate) mod quick_start_result {
        use ricemath_orthopoly::{Error, gauss_legendre, legendre_p_with_derivative};

        fn main() -> Result<(), Error> {
            let (value, slope) = legendre_p_with_derivative(2, 1.0_f64)?;
            println!("P2(1) = {value}, slope = {slope}");
            let mut nodes = [0.0_f64; 4];
            let mut weights = [0.0_f64; 4];
            gauss_legendre(&mut nodes, &mut weights)?;
            let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
            println!("integral of x^2 on [-1, 1] = {integral:.6}");
            Ok(())
        }

        pub(crate) fn run() -> Result<(), Error> {
            main()
        }
    }

    pub(crate) mod quick_start_error {
        use ricemath_orthopoly::legendre_p;

        fn main() {
            match legendre_p(2, f64::NAN) {
                Ok(value) => println!("value = {value}"),
                Err(error) => println!("error: {error}"),
            }
        }

        pub(crate) fn run() {
            main();
        }
    }

    pub(crate) fn example_legendre_p() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p;
        let value = legendre_p(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_legendre_p_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p_with_derivative;
        let (value, slope) = legendre_p_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_legendre_p_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p_all;
        let mut out = [0.0_f64; 4];
        legendre_p_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_t() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t;
        let value = chebyshev_t(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_t_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t_with_derivative;
        let (value, slope) = chebyshev_t_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_t_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t_all;
        let mut out = [0.0_f64; 4];
        chebyshev_t_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_u() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u;
        let value = chebyshev_u(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_u_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u_with_derivative;
        let (value, slope) = chebyshev_u_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_u_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u_all;
        let mut out = [0.0_f64; 4];
        chebyshev_u_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_hermite_h() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h;
        let value = hermite_h(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_hermite_h_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h_with_derivative;
        let (value, slope) = hermite_h_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_hermite_h_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h_all;
        let mut out = [0.0_f64; 4];
        hermite_h_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_hermite_he() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he;
        let value = hermite_he(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_hermite_he_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he_with_derivative;
        let (value, slope) = hermite_he_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_hermite_he_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he_all;
        let mut out = [0.0_f64; 4];
        hermite_he_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_laguerre_l() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l;
        let value = laguerre_l(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_laguerre_l_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l_with_derivative;
        let (value, slope) = laguerre_l_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_laguerre_l_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l_all;
        let mut out = [0.0_f64; 4];
        laguerre_l_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_gen_laguerre_l() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l;
        let value = gen_laguerre_l(3, 0.5_f64, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_gen_laguerre_l_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l_with_derivative;
        let (value, slope) = gen_laguerre_l_with_derivative(3, 0.5_f64, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_gen_laguerre_l_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l_all;
        let mut out = [0.0_f64; 4];
        gen_laguerre_l_all(0.5_f64, 1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_gegenbauer_c() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c;
        let value = gegenbauer_c(3, 1.5_f64, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_gegenbauer_c_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c_with_derivative;
        let (value, slope) = gegenbauer_c_with_derivative(3, 1.5_f64, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_gegenbauer_c_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c_all;
        let mut out = [0.0_f64; 4];
        gegenbauer_c_all(1.5_f64, 0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_jacobi_p() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p;
        let value = jacobi_p(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_jacobi_p_with_derivative() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p_with_derivative;
        let (value, slope) = jacobi_p_with_derivative(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    pub(crate) fn example_jacobi_p_all() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p_all;
        let mut out = [0.0_f64; 4];
        jacobi_p_all(0.5_f64, 1.0_f64, 0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    pub(crate) fn example_recurrence_coefficients() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, recurrence_coefficients};
        let (alpha, beta) = recurrence_coefficients(Family::<f64>::Legendre, 3)?;
        println!("{alpha:.6} {beta:.6}");
        Ok(())
    }

    pub(crate) fn example_recurrence_table() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, recurrence_table};
        let mut alpha = [0.0_f64; 4];
        let mut beta = [0.0_f64; 4];
        recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_legendre() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_legendre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_chebyshev_t() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_chebyshev_t;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_chebyshev_t(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_chebyshev_u() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_chebyshev_u;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_chebyshev_u(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_lobatto_legendre() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_lobatto_legendre;
        let mut nodes = [0.0_f64; 4];
        let mut weights = [0.0_f64; 4];
        gauss_lobatto_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_radau_legendre() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_radau_legendre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_radau_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_hermite() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_hermite;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_hermite(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_hermite_e() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_hermite_e;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_hermite_e(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_laguerre() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_laguerre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_laguerre(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_gen_laguerre() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_gen_laguerre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_gen_laguerre(0.5_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_gegenbauer() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_gegenbauer;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_gegenbauer(1.5_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_jacobi() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_jacobi;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_jacobi(0.5_f64, 1.0_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_gauss_from_recurrence() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, gauss_from_recurrence, recurrence_table};
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_from_recurrence(&alpha, &beta, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    pub(crate) fn example_chebyshev_series() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_series;
        let coeffs = [1.0_f64, 2.0, 3.0];
        let value = chebyshev_series(&coeffs, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_legendre_series() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_series;
        let coeffs = [1.0_f64, 2.0, 3.0];
        let value = legendre_series(&coeffs, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    pub(crate) fn example_stieltjes() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::stieltjes;
        let nodes = [0.0_f64, 1.0, 2.0, 3.0];
        let weights = [1.0_f64; 4];
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        let mut work = [0.0_f64; 8];
        stieltjes(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    pub(crate) fn example_lanczos() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::lanczos;
        let nodes = [0.0_f64, 1.0, 2.0, 3.0];
        let weights = [1.0_f64; 4];
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        let mut work = [0.0_f64; 8];
        lanczos(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    pub(crate) fn example_family_check() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::Family;
        let family = Family::Jacobi { alpha: 0.5_f64, beta: 1.0 };
        family.check()?;
        println!("the family is allowed");
        Ok(())
    }

    pub(crate) fn example_family_support() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::Family;
        let (low, high) = Family::<f64>::Laguerre { alpha: 0.5 }.support();
        println!("{low} {high}");
        Ok(())
    }

    pub(crate) fn example_family_is_symmetric() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::Family;
        println!("{}", Family::<f64>::HermiteH.is_symmetric());
        println!("{}", Family::<f64>::Laguerre { alpha: 0.5 }.is_symmetric());
        Ok(())
    }

    pub(crate) type Runner = fn() -> Result<(), ricemath_orthopoly::Error>;

    /// Each function example, with the name of its README section.
    pub(crate) const RUNNERS: [(&str, Runner); 48] = [
        ("legendre_p", example_legendre_p),
        ("legendre_p_with_derivative", example_legendre_p_with_derivative),
        ("legendre_p_all", example_legendre_p_all),
        ("chebyshev_t", example_chebyshev_t),
        ("chebyshev_t_with_derivative", example_chebyshev_t_with_derivative),
        ("chebyshev_t_all", example_chebyshev_t_all),
        ("chebyshev_u", example_chebyshev_u),
        ("chebyshev_u_with_derivative", example_chebyshev_u_with_derivative),
        ("chebyshev_u_all", example_chebyshev_u_all),
        ("hermite_h", example_hermite_h),
        ("hermite_h_with_derivative", example_hermite_h_with_derivative),
        ("hermite_h_all", example_hermite_h_all),
        ("hermite_he", example_hermite_he),
        ("hermite_he_with_derivative", example_hermite_he_with_derivative),
        ("hermite_he_all", example_hermite_he_all),
        ("laguerre_l", example_laguerre_l),
        ("laguerre_l_with_derivative", example_laguerre_l_with_derivative),
        ("laguerre_l_all", example_laguerre_l_all),
        ("gen_laguerre_l", example_gen_laguerre_l),
        ("gen_laguerre_l_with_derivative", example_gen_laguerre_l_with_derivative),
        ("gen_laguerre_l_all", example_gen_laguerre_l_all),
        ("gegenbauer_c", example_gegenbauer_c),
        ("gegenbauer_c_with_derivative", example_gegenbauer_c_with_derivative),
        ("gegenbauer_c_all", example_gegenbauer_c_all),
        ("jacobi_p", example_jacobi_p),
        ("jacobi_p_with_derivative", example_jacobi_p_with_derivative),
        ("jacobi_p_all", example_jacobi_p_all),
        ("recurrence_coefficients", example_recurrence_coefficients),
        ("recurrence_table", example_recurrence_table),
        ("gauss_legendre", example_gauss_legendre),
        ("gauss_chebyshev_t", example_gauss_chebyshev_t),
        ("gauss_chebyshev_u", example_gauss_chebyshev_u),
        ("gauss_lobatto_legendre", example_gauss_lobatto_legendre),
        ("gauss_radau_legendre", example_gauss_radau_legendre),
        ("gauss_hermite", example_gauss_hermite),
        ("gauss_hermite_e", example_gauss_hermite_e),
        ("gauss_laguerre", example_gauss_laguerre),
        ("gauss_gen_laguerre", example_gauss_gen_laguerre),
        ("gauss_gegenbauer", example_gauss_gegenbauer),
        ("gauss_jacobi", example_gauss_jacobi),
        ("gauss_from_recurrence", example_gauss_from_recurrence),
        ("chebyshev_series", example_chebyshev_series),
        ("legendre_series", example_legendre_series),
        ("stieltjes", example_stieltjes),
        ("lanczos", example_lanczos),
        ("Family::check", example_family_check),
        ("Family::support", example_family_support),
        ("Family::is_symmetric", example_family_is_symmetric),
    ];
}


#[test]
fn dump() {
    let mut out = String::from("{");
    for (name, run) in readme_examples::RUNNERS {
        run().unwrap();
        out.push_str(&format!("{:?}: {:?},", name, readme_examples::take_printed()));
    }
    readme_examples::quick_start_result::run().unwrap();
    out.push_str(&format!("\"quick_start_result\": {:?},", readme_examples::take_printed()));
    readme_examples::quick_start_error::run();
    out.push_str(&format!("\"quick_start_error\": {:?}}}", readme_examples::take_printed()));
    std::fs::write("/tmp/gen_a45176cb/outputs.json", out).unwrap();
}
