package main

import (
	"fmt"

	orthopoly "ricemath.com/orthopoly"
)

func ex0() {
v, err := orthopoly.LegendreP(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
}

func ex1() {
v, d, err := orthopoly.LegendrePWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex2() {
out := make([]float64, 4)
err := orthopoly.LegendrePAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex3() {
v, err := orthopoly.ChebyshevT(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
}

func ex4() {
v, d, err := orthopoly.ChebyshevTWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex5() {
out := make([]float64, 4)
err := orthopoly.ChebyshevTAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex6() {
v, err := orthopoly.ChebyshevU(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
}

func ex7() {
v, d, err := orthopoly.ChebyshevUWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex8() {
out := make([]float64, 4)
err := orthopoly.ChebyshevUAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex9() {
v, err := orthopoly.HermiteH(3, 0.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex10() {
v, d, err := orthopoly.HermiteHWithDerivative(3, 0.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex11() {
out := make([]float64, 4)
err := orthopoly.HermiteHAll(0.5, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex12() {
v, err := orthopoly.HermiteHe(3, 0.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex13() {
v, d, err := orthopoly.HermiteHeWithDerivative(3, 0.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex14() {
out := make([]float64, 4)
err := orthopoly.HermiteHeAll(0.5, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex15() {
v, err := orthopoly.LaguerreL(3, 2.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex16() {
v, d, err := orthopoly.LaguerreLWithDerivative(3, 2.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex17() {
out := make([]float64, 4)
err := orthopoly.LaguerreLAll(2.5, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex18() {
v, err := orthopoly.GenLaguerreL(3, 0.5, 2.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex19() {
v, d, err := orthopoly.GenLaguerreLWithDerivative(3, 0.5, 2.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex20() {
out := make([]float64, 4)
err := orthopoly.GenLaguerreLAll(0.5, 2.5, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex21() {
v, err := orthopoly.GegenbauerC(3, 1.5, 0.3)
fmt.Printf("%.12g %v\n", v, err)
}

func ex22() {
v, d, err := orthopoly.GegenbauerCWithDerivative(3, 1.5, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex23() {
out := make([]float64, 4)
err := orthopoly.GegenbauerCAll(1.5, 0.3, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex24() {
v, err := orthopoly.JacobiP(3, 0.5, 1.5, 0.3)
fmt.Printf("%.12g %v\n", v, err)
}

func ex25() {
v, d, err := orthopoly.JacobiPWithDerivative(3, 0.5, 1.5, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
}

func ex26() {
out := make([]float64, 4)
err := orthopoly.JacobiPAll(0.5, 1.5, 0.3, out)
fmt.Printf("%.12g %v\n", out, err)
}

func ex27() {
a, b, err := orthopoly.RecurrenceCoefficients(orthopoly.Legendre[float64](), 3)
fmt.Printf("%.12g %.12g %v\n", a, b, err)
}

func ex28() {
alpha := make([]float64, 3)
beta := make([]float64, 3)
err := orthopoly.RecurrenceTable(orthopoly.Legendre[float64](), alpha, beta)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
}

func ex29() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex30() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussLobattoLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex31() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussRadauLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex32() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussChebyshevT(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex33() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussChebyshevU(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex34() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussHermite(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex35() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussHermiteE(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex36() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussLaguerre(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex37() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussGenLaguerre(0.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex38() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussGegenbauer(1.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex39() {
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussJacobi(0.5, 1.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex40() {
alpha := make([]float64, 3)
beta := make([]float64, 3)
_ = orthopoly.RecurrenceTable(orthopoly.Legendre[float64](), alpha, beta)
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussFromRecurrence(alpha, beta, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
}

func ex41() {
v, err := orthopoly.ChebyshevSeries([]float64{1, 2, 3}, 0.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex42() {
v, err := orthopoly.LegendreSeries([]float64{1, 2, 3}, 0.5)
fmt.Printf("%.12g %v\n", v, err)
}

func ex43() {
nodes := []float64{-1, 0, 1, 2}
weights := []float64{1, 1, 1, 1}
alpha := make([]float64, 3)
beta := make([]float64, 3)
work := make([]float64, 8)
err := orthopoly.Stieltjes(nodes, weights, alpha, beta, work)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
}

func ex44() {
nodes := []float64{-1, 0, 1, 2}
weights := []float64{1, 1, 1, 1}
alpha := make([]float64, 3)
beta := make([]float64, 3)
work := make([]float64, 8)
err := orthopoly.Lanczos(nodes, weights, alpha, beta, work)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
}

func ex45() {
fmt.Println(orthopoly.Jacobi(0.5, 1.5).Check())
fmt.Println(orthopoly.Laguerre(-2.0).Check())
}

func ex46() {
lo, hi := orthopoly.Laguerre(0.5).Support()
fmt.Println(lo, hi)
}

func ex47() {
fmt.Println(orthopoly.Legendre[float64]().IsSymmetric(), orthopoly.Laguerre(0.5).IsSymmetric())
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
	fmt.Println("=== 45")
	ex45()
	fmt.Println("=== 46")
	ex46()
	fmt.Println("=== 47")
	ex47()
}
