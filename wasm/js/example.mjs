import { readFileSync } from 'node:fs';
import { load, OrthopolyError } from './orthopoly.js';

const o = await load(readFileSync(process.argv[2]));
const f64 = value => value.toPrecision(15);
const f32 = value => value.toPrecision(6);
console.log(`P_3(0.5) = ${f64(o.f64.legendreP(3, 0.5))}`);
const [value, derivative] = o.f32.jacobiPWithDerivative(4, 0.5, -0.25, 0.3);
console.log(`Jacobi f32: value = ${f32(value)}, derivative = ${f32(derivative)}`);
const legendre = o.f64.gaussLegendre(3);
legendre.nodes.forEach((node, i) => {
  console.log(`Legendre: node = ${f64(node)}, weight = ${f64(legendre.weights[i])}`);
});
const hermite = o.f64.gaussHermite(5);
const integral = hermite.nodes.reduce((sum, x, i) => sum + hermite.weights[i] * x ** 4, 0);
console.log(`Integral x^4 exp(-x^2) = ${f64(integral)}`);
const { alpha, beta } = o.f64.recurrenceCoefficients({ name: 'laguerre', alpha: 0.5 }, 2);
console.log(`Laguerre: alpha_2 = ${f64(alpha)}, beta_2 = ${f64(beta)}`);
try {
  o.f64.gegenbauerC(3, 0, 0.5);
} catch (error) {
  if (!(error instanceof OrthopolyError)) throw error;
  console.log(`Gegenbauer: status = ${error.status}, code = ${error.code}, input = ${error.input}, reason = ${error.reason}`);
}
