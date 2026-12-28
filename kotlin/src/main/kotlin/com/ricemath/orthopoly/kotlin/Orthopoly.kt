// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Run: python3 tools/gen_kotlin.py
// A change of this file is an error of kotlin/gate.sh.

package com.ricemath.orthopoly.kotlin

import com.ricemath.orthopoly.Orthopoly as J

/**
 * The functions of the library for Kotlin. Each function calls the Java method
 * of the same name. This object does no calculation and makes no native call.
 */
object Orthopoly {
    /**
     * Value of the Legendre P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendreP(n: Long, x: Double): Double =
        J.legendreP(n, x)

    /**
     * Value and first derivative of the Legendre P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePWithDerivative(n: Long, x: Double): Derivative =
        J.legendrePWithDerivative(n, x)

    /**
     * Values of the Legendre P polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePAll(x: Double, len: Int): DoubleArray =
        J.legendrePAll(x, len)

    /**
     * Value of the Chebyshev T polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevT(n: Long, x: Double): Double =
        J.chebyshevT(n, x)

    /**
     * Value and first derivative of the Chebyshev T polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTWithDerivative(n: Long, x: Double): Derivative =
        J.chebyshevTWithDerivative(n, x)

    /**
     * Values of the Chebyshev T polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTAll(x: Double, len: Int): DoubleArray =
        J.chebyshevTAll(x, len)

    /**
     * Value of the Chebyshev U polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevU(n: Long, x: Double): Double =
        J.chebyshevU(n, x)

    /**
     * Value and first derivative of the Chebyshev U polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUWithDerivative(n: Long, x: Double): Derivative =
        J.chebyshevUWithDerivative(n, x)

    /**
     * Values of the Chebyshev U polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUAll(x: Double, len: Int): DoubleArray =
        J.chebyshevUAll(x, len)

    /**
     * Value of the Hermite H polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteH(n: Long, x: Double): Double =
        J.hermiteH(n, x)

    /**
     * Value and first derivative of the Hermite H polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHWithDerivative(n: Long, x: Double): Derivative =
        J.hermiteHWithDerivative(n, x)

    /**
     * Values of the Hermite H polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHAll(x: Double, len: Int): DoubleArray =
        J.hermiteHAll(x, len)

    /**
     * Value of the Hermite He polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHe(n: Long, x: Double): Double =
        J.hermiteHe(n, x)

    /**
     * Value and first derivative of the Hermite He polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeWithDerivative(n: Long, x: Double): Derivative =
        J.hermiteHeWithDerivative(n, x)

    /**
     * Values of the Hermite He polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeAll(x: Double, len: Int): DoubleArray =
        J.hermiteHeAll(x, len)

    /**
     * Value of the Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreL(n: Long, x: Double): Double =
        J.laguerreL(n, x)

    /**
     * Value and first derivative of the Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLWithDerivative(n: Long, x: Double): Derivative =
        J.laguerreLWithDerivative(n, x)

    /**
     * Values of the Laguerre L polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLAll(x: Double, len: Int): DoubleArray =
        J.laguerreLAll(x, len)

    /**
     * Value of the generalized Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreL(n: Long, alpha: Double, x: Double): Double =
        J.genLaguerreL(n, alpha, x)

    /**
     * Value and first derivative of the generalized Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLWithDerivative(n: Long, alpha: Double, x: Double): Derivative =
        J.genLaguerreLWithDerivative(n, alpha, x)

    /**
     * Values of the generalized Laguerre L polynomials of orders 0 to `len - 1`.
     *
     * @param alpha the parameter alpha
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLAll(alpha: Double, x: Double, len: Int): DoubleArray =
        J.genLaguerreLAll(alpha, x, len)

    /**
     * Value of the Gegenbauer C polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerC(n: Long, lambda: Double, x: Double): Double =
        J.gegenbauerC(n, lambda, x)

    /**
     * Value and first derivative of the Gegenbauer C polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCWithDerivative(n: Long, lambda: Double, x: Double): Derivative =
        J.gegenbauerCWithDerivative(n, lambda, x)

    /**
     * Values of the Gegenbauer C polynomials of orders 0 to `len - 1`.
     *
     * @param lambda the parameter lambda
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCAll(lambda: Double, x: Double, len: Int): DoubleArray =
        J.gegenbauerCAll(lambda, x, len)

    /**
     * Value of the Jacobi P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiP(n: Long, alpha: Double, beta: Double, x: Double): Double =
        J.jacobiP(n, alpha, beta, x)

    /**
     * Value and first derivative of the Jacobi P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPWithDerivative(n: Long, alpha: Double, beta: Double, x: Double): Derivative =
        J.jacobiPWithDerivative(n, alpha, beta, x)

    /**
     * Values of the Jacobi P polynomials of orders 0 to `len - 1`.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPAll(alpha: Double, beta: Double, x: Double, len: Int): DoubleArray =
        J.jacobiPAll(alpha, beta, x, len)

    /**
     * Checks the parameters of a family.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familyCheck(family: Family, a: Double = 0.0, b: Double = 0.0): Unit =
        J.familyCheck(family, a, b)

    /**
     * Gives the end points of the support interval, without a check of the parameters.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return the end points
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familySupport(family: Family, a: Double = 0.0, b: Double = 0.0): Support =
        J.familySupport(family, a, b)

    /**
     * Tells whether the weight of a family is symmetric.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return true when the weight is symmetric
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familyIsSymmetric(family: Family, a: Double = 0.0, b: Double = 0.0): Boolean =
        J.familyIsSymmetric(family, a, b)

    /**
     * Gives the monic recurrence pair at index `k`.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param k the index, 0 or more
     * @return the pair alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceCoefficients(family: Family, a: Double = 0.0, b: Double = 0.0, k: Long): RecurrencePair =
        J.recurrenceCoefficients(family, a, b, k)

    /**
     * Gives the monic recurrence pairs of indices 0 to `len - 1`.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param len the number of pairs, 1 or more
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceTable(family: Family, a: Double = 0.0, b: Double = 0.0, len: Int): MonicPairs =
        J.recurrenceTable(family, a, b, len)

    /**
     * Sums a series of Chebyshev T polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevSeries(coeffs: DoubleArray, x: Double): Double =
        J.chebyshevSeries(coeffs, x)

    /**
     * Sums a series of Legendre P polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendreSeries(coeffs: DoubleArray, x: Double): Double =
        J.legendreSeries(coeffs, x)

    /**
     * Gives the Gauss-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLegendre(n: Int): Rule =
        J.gaussLegendre(n)

    /**
     * Gives the Gauss-Chebyshev T rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussChebyshevT(n: Int): Rule =
        J.gaussChebyshevT(n)

    /**
     * Gives the Gauss-Chebyshev U rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussChebyshevU(n: Int): Rule =
        J.gaussChebyshevU(n)

    /**
     * Gives the Gauss-Lobatto-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLobattoLegendre(n: Int): Rule =
        J.gaussLobattoLegendre(n)

    /**
     * Gives the left Gauss-Radau-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussRadauLegendre(n: Int): Rule =
        J.gaussRadauLegendre(n)

    /**
     * Gives the Gauss-Hermite rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussHermite(n: Int): Rule =
        J.gaussHermite(n)

    /**
     * Gives the Gauss-Hermite-E rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussHermiteE(n: Int): Rule =
        J.gaussHermiteE(n)

    /**
     * Gives the Gauss-Laguerre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLaguerre(n: Int): Rule =
        J.gaussLaguerre(n)

    /**
     * Gives the generalized Gauss-Laguerre rule with `n` nodes.
     *
     * @param alpha the parameter alpha
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussGenLaguerre(alpha: Double, n: Int): Rule =
        J.gaussGenLaguerre(alpha, n)

    /**
     * Gives the Gauss-Gegenbauer rule with `n` nodes.
     *
     * @param lambda the parameter lambda
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussGegenbauer(lambda: Double, n: Int): Rule =
        J.gaussGegenbauer(lambda, n)

    /**
     * Gives the Gauss-Jacobi rule with `n` nodes.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussJacobi(alpha: Double, beta: Double, n: Int): Rule =
        J.gaussJacobi(alpha, beta, n)

    /**
     * Gives a Gauss rule from monic recurrence coefficients.
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta, as many as alpha
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussFromRecurrence(alpha: DoubleArray, beta: DoubleArray): Rule =
        J.gaussFromRecurrence(alpha, beta)

    /**
     * Gives `m` monic recurrence pairs from a discrete measure with the Stieltjes method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun stieltjes(nodes: DoubleArray, weights: DoubleArray, m: Int): MonicPairs =
        J.stieltjes(nodes, weights, m)

    /**
     * Gives `m` monic recurrence pairs from a discrete measure with the Lanczos method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun lanczos(nodes: DoubleArray, weights: DoubleArray, m: Int): MonicPairs =
        J.lanczos(nodes, weights, m)

    /**
     * Value of the Legendre P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendreP(n: Long, x: Float): Float =
        J.legendreP(n, x)

    /**
     * Value and first derivative of the Legendre P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.legendrePWithDerivative(n, x)

    /**
     * Values of the Legendre P polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePAll(x: Float, len: Int): FloatArray =
        J.legendrePAll(x, len)

    /**
     * Value of the Chebyshev T polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevT(n: Long, x: Float): Float =
        J.chebyshevT(n, x)

    /**
     * Value and first derivative of the Chebyshev T polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.chebyshevTWithDerivative(n, x)

    /**
     * Values of the Chebyshev T polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTAll(x: Float, len: Int): FloatArray =
        J.chebyshevTAll(x, len)

    /**
     * Value of the Chebyshev U polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevU(n: Long, x: Float): Float =
        J.chebyshevU(n, x)

    /**
     * Value and first derivative of the Chebyshev U polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.chebyshevUWithDerivative(n, x)

    /**
     * Values of the Chebyshev U polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUAll(x: Float, len: Int): FloatArray =
        J.chebyshevUAll(x, len)

    /**
     * Value of the Hermite H polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteH(n: Long, x: Float): Float =
        J.hermiteH(n, x)

    /**
     * Value and first derivative of the Hermite H polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.hermiteHWithDerivative(n, x)

    /**
     * Values of the Hermite H polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHAll(x: Float, len: Int): FloatArray =
        J.hermiteHAll(x, len)

    /**
     * Value of the Hermite He polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHe(n: Long, x: Float): Float =
        J.hermiteHe(n, x)

    /**
     * Value and first derivative of the Hermite He polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.hermiteHeWithDerivative(n, x)

    /**
     * Values of the Hermite He polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeAll(x: Float, len: Int): FloatArray =
        J.hermiteHeAll(x, len)

    /**
     * Value of the Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreL(n: Long, x: Float): Float =
        J.laguerreL(n, x)

    /**
     * Value and first derivative of the Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLWithDerivative(n: Long, x: Float): DerivativeF32 =
        J.laguerreLWithDerivative(n, x)

    /**
     * Values of the Laguerre L polynomials of orders 0 to `len - 1`.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLAll(x: Float, len: Int): FloatArray =
        J.laguerreLAll(x, len)

    /**
     * Value of the generalized Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreL(n: Long, alpha: Float, x: Float): Float =
        J.genLaguerreL(n, alpha, x)

    /**
     * Value and first derivative of the generalized Laguerre L polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLWithDerivative(n: Long, alpha: Float, x: Float): DerivativeF32 =
        J.genLaguerreLWithDerivative(n, alpha, x)

    /**
     * Values of the generalized Laguerre L polynomials of orders 0 to `len - 1`.
     *
     * @param alpha the parameter alpha
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLAll(alpha: Float, x: Float, len: Int): FloatArray =
        J.genLaguerreLAll(alpha, x, len)

    /**
     * Value of the Gegenbauer C polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerC(n: Long, lambda: Float, x: Float): Float =
        J.gegenbauerC(n, lambda, x)

    /**
     * Value and first derivative of the Gegenbauer C polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCWithDerivative(n: Long, lambda: Float, x: Float): DerivativeF32 =
        J.gegenbauerCWithDerivative(n, lambda, x)

    /**
     * Values of the Gegenbauer C polynomials of orders 0 to `len - 1`.
     *
     * @param lambda the parameter lambda
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCAll(lambda: Float, x: Float, len: Int): FloatArray =
        J.gegenbauerCAll(lambda, x, len)

    /**
     * Value of the Jacobi P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiP(n: Long, alpha: Float, beta: Float, x: Float): Float =
        J.jacobiP(n, alpha, beta, x)

    /**
     * Value and first derivative of the Jacobi P polynomial of order `n`.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPWithDerivative(n: Long, alpha: Float, beta: Float, x: Float): DerivativeF32 =
        J.jacobiPWithDerivative(n, alpha, beta, x)

    /**
     * Values of the Jacobi P polynomials of orders 0 to `len - 1`.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of `len` values
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPAll(alpha: Float, beta: Float, x: Float, len: Int): FloatArray =
        J.jacobiPAll(alpha, beta, x, len)

    /**
     * Checks the parameters of a family.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familyCheck(family: Family, a: Float, b: Float): Unit =
        J.familyCheck(family, a, b)

    /**
     * Gives the end points of the support interval, without a check of the parameters.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return the end points
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familySupport(family: Family, a: Float, b: Float): SupportF32 =
        J.familySupport(family, a, b)

    /**
     * Tells whether the weight of a family is symmetric.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return true when the weight is symmetric
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun familyIsSymmetric(family: Family, a: Float, b: Float): Boolean =
        J.familyIsSymmetric(family, a, b)

    /**
     * Gives the monic recurrence pair at index `k`.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param k the index, 0 or more
     * @return the pair alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceCoefficients(family: Family, a: Float, b: Float, k: Long): RecurrencePairF32 =
        J.recurrenceCoefficients(family, a, b, k)

    /**
     * Gives the monic recurrence pairs of indices 0 to `len - 1`.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param len the number of pairs, 1 or more
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceTable(family: Family, a: Float, b: Float, len: Int): MonicPairsF32 =
        J.recurrenceTable(family, a, b, len)

    /**
     * Sums a series of Chebyshev T polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevSeries(coeffs: FloatArray, x: Float): Float =
        J.chebyshevSeries(coeffs, x)

    /**
     * Sums a series of Legendre P polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendreSeries(coeffs: FloatArray, x: Float): Float =
        J.legendreSeries(coeffs, x)

    /**
     * Gives the Gauss-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLegendreF32(n: Int): RuleF32 =
        J.gaussLegendreF32(n)

    /**
     * Gives the Gauss-Chebyshev T rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussChebyshevTF32(n: Int): RuleF32 =
        J.gaussChebyshevTF32(n)

    /**
     * Gives the Gauss-Chebyshev U rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussChebyshevUF32(n: Int): RuleF32 =
        J.gaussChebyshevUF32(n)

    /**
     * Gives the Gauss-Lobatto-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLobattoLegendreF32(n: Int): RuleF32 =
        J.gaussLobattoLegendreF32(n)

    /**
     * Gives the left Gauss-Radau-Legendre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussRadauLegendreF32(n: Int): RuleF32 =
        J.gaussRadauLegendreF32(n)

    /**
     * Gives the Gauss-Hermite rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussHermiteF32(n: Int): RuleF32 =
        J.gaussHermiteF32(n)

    /**
     * Gives the Gauss-Hermite-E rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussHermiteEF32(n: Int): RuleF32 =
        J.gaussHermiteEF32(n)

    /**
     * Gives the Gauss-Laguerre rule with `n` nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussLaguerreF32(n: Int): RuleF32 =
        J.gaussLaguerreF32(n)

    /**
     * Gives the generalized Gauss-Laguerre rule with `n` nodes.
     *
     * @param alpha the parameter alpha
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussGenLaguerre(alpha: Float, n: Int): RuleF32 =
        J.gaussGenLaguerre(alpha, n)

    /**
     * Gives the Gauss-Gegenbauer rule with `n` nodes.
     *
     * @param lambda the parameter lambda
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussGegenbauer(lambda: Float, n: Int): RuleF32 =
        J.gaussGegenbauer(lambda, n)

    /**
     * Gives the Gauss-Jacobi rule with `n` nodes.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussJacobi(alpha: Float, beta: Float, n: Int): RuleF32 =
        J.gaussJacobi(alpha, beta, n)

    /**
     * Gives a Gauss rule from monic recurrence coefficients.
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta, as many as alpha
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gaussFromRecurrence(alpha: FloatArray, beta: FloatArray): RuleF32 =
        J.gaussFromRecurrence(alpha, beta)

    /**
     * Gives `m` monic recurrence pairs from a discrete measure with the Stieltjes method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun stieltjes(nodes: FloatArray, weights: FloatArray, m: Int): MonicPairsF32 =
        J.stieltjes(nodes, weights, m)

    /**
     * Gives `m` monic recurrence pairs from a discrete measure with the Lanczos method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun lanczos(nodes: FloatArray, weights: FloatArray, m: Int): MonicPairsF32 =
        J.lanczos(nodes, weights, m)

    /**
     * Gives the version of the core library.
     *
     * @return the version text
     */
    @JvmStatic
    fun version(): String =
        J.version()

    /**
     * Gives the largest supported polynomial order.
     *
     * @return the largest order
     */
    @JvmStatic
    fun maxOrder(): Long =
        J.maxOrder()

    /**
     * Propagates uncertainty through the Legendre P polynomial of order `n`. The inputs of
     * every method that ends in Propagate are given in the order of the plain method: the
     * parameters, then the point.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the row-major correlation matrix with one row for each input, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.legendrePPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Legendre P polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.legendrePWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Chebyshev T polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.chebyshevTPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Chebyshev T polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.chebyshevTWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Chebyshev U polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.chebyshevUPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Chebyshev U polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.chebyshevUWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Hermite H polynomial (physicists).
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.hermiteHPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Hermite H polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.hermiteHWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Hermite He polynomial (probabilists).
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.hermiteHePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Hermite He polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.hermiteHeWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Laguerre L polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.laguerreLPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Laguerre L polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.laguerreLWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Gegenbauer C polynomial. The inputs are lambda, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.gegenbauerCPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Gegenbauer C polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: lambda, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.gegenbauerCWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the generalized Laguerre polynomial. The inputs are alpha, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.genLaguerreLPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the generalized Laguerre polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: alpha, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.genLaguerreLWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Jacobi P polynomial. The inputs are alpha, beta, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated =
        J.jacobiPPropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through the Jacobi P polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: alpha, beta, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.jacobiPWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#legendrePPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.legendrePPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#legendrePWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun legendrePWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.legendrePWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#chebyshevTPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.chebyshevTPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#chebyshevTWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevTWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.chebyshevTWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#chebyshevUPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.chebyshevUPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#chebyshevUWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun chebyshevUWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.chebyshevUWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#hermiteHPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.hermiteHPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#hermiteHWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.hermiteHWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#hermiteHePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.hermiteHePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#hermiteHeWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun hermiteHeWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.hermiteHeWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#laguerreLPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.laguerreLPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#laguerreLWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun laguerreLWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.laguerreLWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#gegenbauerCPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.gegenbauerCPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#gegenbauerCWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun gegenbauerCWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.gegenbauerCWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#genLaguerreLPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.genLaguerreLPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#genLaguerreLWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun genLaguerreLWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.genLaguerreLWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#jacobiPPropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPPropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): Propagated =
        J.jacobiPPropagate(n, values, stdDevs, corr)

    /**
     * Float form of `#jacobiPWithDerivativePropagate(long, double[], double[], double[][])`. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun jacobiPWithDerivativePropagate(n: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.jacobiPWithDerivativePropagate(n, values, stdDevs, corr)

    /**
     * Propagates uncertainty through legendreP and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun legendreP(n: Long, x: Measured): Propagated =
        J.legendreP(n, x)

    /**
     * Propagates uncertainty through legendreP and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun legendrePWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.legendrePWithDerivative(n, x)

    /**
     * Propagates uncertainty through chebyshevT and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun chebyshevT(n: Long, x: Measured): Propagated =
        J.chebyshevT(n, x)

    /**
     * Propagates uncertainty through chebyshevT and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun chebyshevTWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.chebyshevTWithDerivative(n, x)

    /**
     * Propagates uncertainty through chebyshevU and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun chebyshevU(n: Long, x: Measured): Propagated =
        J.chebyshevU(n, x)

    /**
     * Propagates uncertainty through chebyshevU and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun chebyshevUWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.chebyshevUWithDerivative(n, x)

    /**
     * Propagates uncertainty through hermiteH and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun hermiteH(n: Long, x: Measured): Propagated =
        J.hermiteH(n, x)

    /**
     * Propagates uncertainty through hermiteH and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun hermiteHWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.hermiteHWithDerivative(n, x)

    /**
     * Propagates uncertainty through hermiteHe and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun hermiteHe(n: Long, x: Measured): Propagated =
        J.hermiteHe(n, x)

    /**
     * Propagates uncertainty through hermiteHe and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun hermiteHeWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.hermiteHeWithDerivative(n, x)

    /**
     * Propagates uncertainty through laguerreL and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun laguerreL(n: Long, x: Measured): Propagated =
        J.laguerreL(n, x)

    /**
     * Propagates uncertainty through laguerreL and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun laguerreLWithDerivative(n: Long, x: Measured): PropagatedPair =
        J.laguerreLWithDerivative(n, x)

    /**
     * Propagates uncertainty through gegenbauerC and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param lambdaIn the measured input lambda
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun gegenbauerC(n: Long, lambdaIn: Measured, x: Measured): Propagated =
        J.gegenbauerC(n, lambdaIn, x)

    /**
     * Propagates uncertainty through gegenbauerC and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param lambdaIn the measured input lambda
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun gegenbauerCWithDerivative(n: Long, lambdaIn: Measured, x: Measured): PropagatedPair =
        J.gegenbauerCWithDerivative(n, lambdaIn, x)

    /**
     * Propagates uncertainty through genLaguerreL and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun genLaguerreL(n: Long, alpha: Measured, x: Measured): Propagated =
        J.genLaguerreL(n, alpha, x)

    /**
     * Propagates uncertainty through genLaguerreL and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun genLaguerreLWithDerivative(n: Long, alpha: Measured, x: Measured): PropagatedPair =
        J.genLaguerreLWithDerivative(n, alpha, x)

    /**
     * Propagates uncertainty through jacobiP and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param beta the measured input beta
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun jacobiP(n: Long, alpha: Measured, beta: Measured, x: Measured): Propagated =
        J.jacobiP(n, alpha, beta, x)

    /**
     * Propagates uncertainty through jacobiP and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use `Measured#exact(double)` for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param beta the measured input beta
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun jacobiPWithDerivative(n: Long, alpha: Measured, beta: Measured, x: Measured): PropagatedPair =
        J.jacobiPWithDerivative(n, alpha, beta, x)

    /**
     * Gives the recurrence pair of one index with its uncertainty and its gradient. The first result
     * is alpha and the second is beta; each gradient has the partial derivatives for a and b.
     *
     * @param family the family
     * @param k the index, 0 or more
     * @param values the values of the two parameters a and b
     * @param stdDevs the standard deviations of a and b, finite and not negative
     * @param corr the 2 by 2 correlation matrix, or null for the identity
     * @return the results alpha (first) and beta (second)
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceCoefficientsPropagate(family: Family, k: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair =
        J.recurrenceCoefficientsPropagate(family, k, values, stdDevs, corr)

    /**
     * Float form of `#recurrenceCoefficientsPropagate(Family, long, double[], double[], double[][])`.
     *
     * @param family the family
     * @param k the index, 0 or more
     * @param values the values of the two parameters a and b
     * @param stdDevs the standard deviations of a and b, finite and not negative
     * @param corr the 2 by 2 correlation matrix, or null for the identity
     * @return the results alpha (first) and beta (second)
     * @throws OrthopolyException when the library rejects the input
     */
    @JvmStatic
    fun recurrenceCoefficientsPropagate(family: Family, k: Long, values: FloatArray, stdDevs: FloatArray, corr: Array<FloatArray>? = null): PropagatedPair =
        J.recurrenceCoefficientsPropagate(family, k, values, stdDevs, corr)

    /**
     * Measured form of `#recurrenceCoefficients(Family, double, double, long)`. The first result
     * is alpha and the second is beta.
     *
     * @param family the family
     * @param a the first parameter of the family
     * @param b the second parameter of the family
     * @param k the index, 0 or more
     * @return the results alpha (first) and beta (second), with their warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    @JvmStatic
    fun recurrenceCoefficients(family: Family, a: Measured, b: Measured, k: Long): PropagatedPair =
        J.recurrenceCoefficients(family, a, b, k)

    /**
     * Value of the associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendreP(l: Long, m: Long, x: Double, phase: Phase): Double =
        J.assocLegendreP(l, m, x, phase)

    /**
     * Value of the associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePWithDtheta(l: Long, m: Long, theta: Double, phase: Phase): Derivative =
        J.assocLegendrePWithDtheta(l, m, theta, phase)

    /**
     * Table of the associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePAll(lmax: Int, x: Double, phase: Phase): DoubleArray =
        J.assocLegendrePAll(lmax, x, phase)

    /**
     * Value of the orthonormal associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendrePOrthonormal(l: Long, m: Long, x: Double, phase: Phase): Double =
        J.assocLegendrePOrthonormal(l, m, x, phase)

    /**
     * Value of the orthonormal associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePOrthonormalWithDtheta(l: Long, m: Long, theta: Double, phase: Phase): Derivative =
        J.assocLegendrePOrthonormalWithDtheta(l, m, theta, phase)

    /**
     * Table of the orthonormal associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePOrthonormalAll(lmax: Int, x: Double, phase: Phase): DoubleArray =
        J.assocLegendrePOrthonormalAll(lmax, x, phase)

    /**
     * Value of the Schmidt semi-normalised associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendrePSchmidt(l: Long, m: Long, x: Double, phase: Phase): Double =
        J.assocLegendrePSchmidt(l, m, x, phase)

    /**
     * Value of the Schmidt semi-normalised associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePSchmidtWithDtheta(l: Long, m: Long, theta: Double, phase: Phase): Derivative =
        J.assocLegendrePSchmidtWithDtheta(l, m, theta, phase)

    /**
     * Table of the Schmidt semi-normalised associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePSchmidtAll(lmax: Int, x: Double, phase: Phase): DoubleArray =
        J.assocLegendrePSchmidtAll(lmax, x, phase)

    /**
     * Complex spherical harmonic of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the real and imaginary parts
     */
    @JvmStatic
    fun complexSphericalHarmonic(l: Long, m: Long, theta: Double, phi: Double, phase: Phase): Spherical =
        J.complexSphericalHarmonic(l, m, theta, phi, phase)

    /**
     * Real spherical harmonic of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun realSphericalHarmonic(l: Long, m: Long, theta: Double, phi: Double, phase: Phase): Double =
        J.realSphericalHarmonic(l, m, theta, phi, phase)

    /**
     * Radial Zernike polynomial R(n, m) at rho.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value
     */
    @JvmStatic
    fun zernikeRadial(n: Long, m: Long, rho: Double): Double =
        J.zernikeRadial(n, m, rho)

    /**
     * Radial Zernike polynomial and its derivative in rho.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value and the derivative
     */
    @JvmStatic
    fun zernikeRadialWithDerivative(n: Long, m: Long, rho: Double): Derivative =
        J.zernikeRadialWithDerivative(n, m, rho)

    /**
     * Zernike polynomial at the polar point (rho, theta).
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernike(n: Long, m: Long, rho: Double, theta: Double, norm: ZernikeNorm): Double =
        J.zernike(n, m, rho, theta, norm)

    /**
     * Zernike polynomial and its Cartesian gradient at (x, y).
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param x the x coordinate, inside the unit disc
     * @param y the y coordinate, inside the unit disc
     * @param norm the normalisation
     * @return the value and the gradient
     */
    @JvmStatic
    fun zernikeWithGradient(n: Long, m: Long, x: Double, y: Double, norm: ZernikeNorm): Gradient =
        J.zernikeWithGradient(n, m, x, y, norm)

    /**
     * Wavefront sum of the Zernike terms at the polar point (rho, theta).
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @return the value
     */
    @JvmStatic
    fun zernikeWavefront(coeffs: DoubleArray, order: ZernikeOrder, norm: ZernikeNorm, rho: Double, theta: Double): Double =
        J.zernikeWavefront(coeffs, order, norm, rho, theta)

    /**
     * Wavefront sum and its Cartesian gradient at (x, y).
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param x the x coordinate
     * @param y the y coordinate
     * @return the value and the gradient
     */
    @JvmStatic
    fun zernikeWavefrontWithGradient(coeffs: DoubleArray, order: ZernikeOrder, norm: ZernikeNorm, x: Double, y: Double): Gradient =
        J.zernikeWavefrontWithGradient(coeffs, order, norm, x, y)

    /**
     * Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).
     * @param order the index order
     * @param norm the normalisation
     * @param xs the x coordinates
     * @param ys the y coordinates
     * @param values the values at the points
     * @param ncoeffs the number of coefficients, 1 or more
     * @return an array of ncoeffs coefficients
     */
    @JvmStatic
    fun zernikeFit(order: ZernikeOrder, norm: ZernikeNorm, xs: DoubleArray, ys: DoubleArray, values: DoubleArray, ncoeffs: Int): DoubleArray =
        J.zernikeFit(order, norm, xs, ys, values, ncoeffs)

    /**
     * Rms wavefront error of the coefficients, piston left out.
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernikeRms(coeffs: DoubleArray, order: ZernikeOrder, norm: ZernikeNorm): Double =
        J.zernikeRms(coeffs, order, norm)

    /**
     * Rms wavefront error of the coefficients, piston kept.
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernikeRmsTotal(coeffs: DoubleArray, order: ZernikeOrder, norm: ZernikeNorm): Double =
        J.zernikeRmsTotal(coeffs, order, norm)

    /**
     * Value of the associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendreP(l: Long, m: Long, x: Float, phase: Phase): Float =
        J.assocLegendreP(l, m, x, phase)

    /**
     * Value of the associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePWithDtheta(l: Long, m: Long, theta: Float, phase: Phase): DerivativeF32 =
        J.assocLegendrePWithDtheta(l, m, theta, phase)

    /**
     * Table of the associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePAll(lmax: Int, x: Float, phase: Phase): FloatArray =
        J.assocLegendrePAll(lmax, x, phase)

    /**
     * Value of the orthonormal associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendrePOrthonormal(l: Long, m: Long, x: Float, phase: Phase): Float =
        J.assocLegendrePOrthonormal(l, m, x, phase)

    /**
     * Value of the orthonormal associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePOrthonormalWithDtheta(l: Long, m: Long, theta: Float, phase: Phase): DerivativeF32 =
        J.assocLegendrePOrthonormalWithDtheta(l, m, theta, phase)

    /**
     * Table of the orthonormal associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePOrthonormalAll(lmax: Int, x: Float, phase: Phase): FloatArray =
        J.assocLegendrePOrthonormalAll(lmax, x, phase)

    /**
     * Value of the Schmidt semi-normalised associated Legendre function of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun assocLegendrePSchmidt(l: Long, m: Long, x: Float, phase: Phase): Float =
        J.assocLegendrePSchmidt(l, m, x, phase)

    /**
     * Value of the Schmidt semi-normalised associated Legendre function and its derivative in theta.
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     */
    @JvmStatic
    fun assocLegendrePSchmidtWithDtheta(l: Long, m: Long, theta: Float, phase: Phase): DerivativeF32 =
        J.assocLegendrePSchmidtWithDtheta(l, m, theta, phase)

    /**
     * Table of the Schmidt semi-normalised associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     */
    @JvmStatic
    fun assocLegendrePSchmidtAll(lmax: Int, x: Float, phase: Phase): FloatArray =
        J.assocLegendrePSchmidtAll(lmax, x, phase)

    /**
     * Complex spherical harmonic of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the real and imaginary parts
     */
    @JvmStatic
    fun complexSphericalHarmonic(l: Long, m: Long, theta: Float, phi: Float, phase: Phase): SphericalF32 =
        J.complexSphericalHarmonic(l, m, theta, phi, phase)

    /**
     * Real spherical harmonic of degree l and order m.
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the value
     */
    @JvmStatic
    fun realSphericalHarmonic(l: Long, m: Long, theta: Float, phi: Float, phase: Phase): Float =
        J.realSphericalHarmonic(l, m, theta, phi, phase)

    /**
     * Radial Zernike polynomial R(n, m) at rho.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value
     */
    @JvmStatic
    fun zernikeRadial(n: Long, m: Long, rho: Float): Float =
        J.zernikeRadial(n, m, rho)

    /**
     * Radial Zernike polynomial and its derivative in rho.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value and the derivative
     */
    @JvmStatic
    fun zernikeRadialWithDerivative(n: Long, m: Long, rho: Float): DerivativeF32 =
        J.zernikeRadialWithDerivative(n, m, rho)

    /**
     * Zernike polynomial at the polar point (rho, theta).
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernike(n: Long, m: Long, rho: Float, theta: Float, norm: ZernikeNorm): Float =
        J.zernike(n, m, rho, theta, norm)

    /**
     * Zernike polynomial and its Cartesian gradient at (x, y).
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param x the x coordinate, inside the unit disc
     * @param y the y coordinate, inside the unit disc
     * @param norm the normalisation
     * @return the value and the gradient
     */
    @JvmStatic
    fun zernikeWithGradient(n: Long, m: Long, x: Float, y: Float, norm: ZernikeNorm): GradientF32 =
        J.zernikeWithGradient(n, m, x, y, norm)

    /**
     * Wavefront sum of the Zernike terms at the polar point (rho, theta).
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @return the value
     */
    @JvmStatic
    fun zernikeWavefront(coeffs: FloatArray, order: ZernikeOrder, norm: ZernikeNorm, rho: Float, theta: Float): Float =
        J.zernikeWavefront(coeffs, order, norm, rho, theta)

    /**
     * Wavefront sum and its Cartesian gradient at (x, y).
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param x the x coordinate
     * @param y the y coordinate
     * @return the value and the gradient
     */
    @JvmStatic
    fun zernikeWavefrontWithGradient(coeffs: FloatArray, order: ZernikeOrder, norm: ZernikeNorm, x: Float, y: Float): GradientF32 =
        J.zernikeWavefrontWithGradient(coeffs, order, norm, x, y)

    /**
     * Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).
     * @param order the index order
     * @param norm the normalisation
     * @param xs the x coordinates
     * @param ys the y coordinates
     * @param values the values at the points
     * @param ncoeffs the number of coefficients, 1 or more
     * @return an array of ncoeffs coefficients
     */
    @JvmStatic
    fun zernikeFit(order: ZernikeOrder, norm: ZernikeNorm, xs: FloatArray, ys: FloatArray, values: FloatArray, ncoeffs: Int): FloatArray =
        J.zernikeFit(order, norm, xs, ys, values, ncoeffs)

    /**
     * Rms wavefront error of the coefficients, piston left out.
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernikeRms(coeffs: FloatArray, order: ZernikeOrder, norm: ZernikeNorm): Float =
        J.zernikeRms(coeffs, order, norm)

    /**
     * Rms wavefront error of the coefficients, piston kept.
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     */
    @JvmStatic
    fun zernikeRmsTotal(coeffs: FloatArray, order: ZernikeOrder, norm: ZernikeNorm): Float =
        J.zernikeRmsTotal(coeffs, order, norm)

    /**
     * Length of the work buffer of the fit, (ncoeffs + 1)^2.
     * @param ncoeffs the number of coefficients
     * @return the length
     */
    @JvmStatic
    fun zernikeFitWorkLen(ncoeffs: Long): Long =
        J.zernikeFitWorkLen(ncoeffs)

    /**
     * Converts the Osa index j to (n, m).
     * @param j the index, 0 or more for Osa, 1 or more for Noll
     * @return n and m
     */
    @JvmStatic
    fun zernikeOsaToNm(j: Long): ZernikeIndex =
        J.zernikeOsaToNm(j)

    /**
     * Converts the Noll index j to (n, m).
     * @param j the index, 0 or more for Osa, 1 or more for Noll
     * @return n and m
     */
    @JvmStatic
    fun zernikeNollToNm(j: Long): ZernikeIndex =
        J.zernikeNollToNm(j)

    /**
     * Converts (n, m) to the Osa index j.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order
     * @return the index j
     */
    @JvmStatic
    fun zernikeNmToOsa(n: Long, m: Long): Long =
        J.zernikeNmToOsa(n, m)

    /**
     * Converts (n, m) to the Noll index j.
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order
     * @return the index j
     */
    @JvmStatic
    fun zernikeNmToNoll(n: Long, m: Long): Long =
        J.zernikeNmToNoll(n, m)
}
