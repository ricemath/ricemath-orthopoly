with Ricemath_Orthopoly;

--  The Gauss-Legendre rule (Rust src/gauss_legendre.rs). Nodes and weights
--  are dimensionless, on [-1, 1] with unit weight. All arrays have
--  'First = 0.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gauss_Legendre with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  Writes the n = Nodes'Length nodes in rising order and their weights.
   --  The nodes are the zeros of P_n; the weights are
   --  2 / ((1 - x^2) P_n'(x)^2). Newton iteration starts at
   --  cos (pi (i + 3/4) / (n + 1/2)); symmetric nodes share a weight
   --  (DLMF 3.5.21). Errors, in the order of the checks: Empty_Slice or
   --  Order_Too_Large (nodes), Length_Mismatch (weights); both arrays stay
   --  unchanged then. No_Convergence after 100 Newton steps for a root.
   procedure Gauss_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;
end Ricemath_Orthopoly_Gauss_Legendre;
