package com.ricemath.orthopoly;

/**
 * The two outputs of a propagation through a function with a derivative.
 *
 * @param value the polynomial value
 * @param derivative the first derivative
 */
public record PropagatedPair(Propagated value, Propagated derivative) {
}
