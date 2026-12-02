#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Run the computations of capi/examples/example.c through ctypes."""

import sys

import ricemath_orthopoly as op

value = op.legendre_p(3, 0.5)
sys.stdout.write(f"P_3(0.5) = {value:.15g}\n")
value, derivative = op.jacobi_p_with_derivative_f32(4, 0.5, -0.25, 0.3)
sys.stdout.write(f"Jacobi f32: value = {value:.6g}, derivative = {derivative:.6g}\n")
nodes, weights = op.gauss_legendre(3)
for node, weight in zip(nodes, weights, strict=True):
    sys.stdout.write(f"Legendre: node = {node:.15g}, weight = {weight:.15g}\n")
nodes, weights = op.gauss_hermite(5)
integral = 0.0
for node, weight in zip(nodes, weights, strict=True):
    integral += weight * node * node * node * node
sys.stdout.write(f"Integral x^4 exp(-x^2) = {integral:.15g}\n")
alpha, beta = op.recurrence_coefficients(op.Family.LAGUERRE, 2, 0.5)
sys.stdout.write(f"Laguerre: alpha_2 = {alpha:.15g}, beta_2 = {beta:.15g}\n")
try:
    op.gegenbauer_c(3, 0, 0.5)
except op.InvalidInputError as error:
    sys.stdout.write(
        f"Gegenbauer: status = {error.status} ({error.status_name}), "
        f"name = {error.name}, reason = {error.reason}\n",
    )
