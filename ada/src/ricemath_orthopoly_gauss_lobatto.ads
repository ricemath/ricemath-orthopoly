with Ricemath_Orthopoly;

--  The Gauss-Lobatto and left Gauss-Radau rules for the unit weight on
--  [-1, 1] (Rust src/gauss_lobatto.rs). Nodes and weights are
--  dimensionless. All arrays have 'First = 0.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gauss_Lobatto with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  The n-point rule with nodes -1 and 1; the interior nodes are the
   --  zeros of P'(n-1), found by Newton iteration (64 steps for a node).
   --  Weights are 2 / (n (n - 1) P(n-1)(x)^2). Errors, in the order of the
   --  checks: Empty_Slice or Order_Too_Large (nodes), Length_Mismatch
   --  (weights), Invalid_Input (nodes) for n = 1. Those leave both arrays
   --  unchanged. No_Convergence for a failed Newton iteration; the arrays
   --  can then be partly written.
   procedure Gauss_Lobatto_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;

   --  The n-point rule with the node -1 and weight 2 / n^2; the other nodes
   --  are the zeros of (P(n-1) + P(n)) / (1 + x). One node is valid.
   --  Errors as for Lobatto, without the n = 1 case.
   procedure Gauss_Radau_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;
end Ricemath_Orthopoly_Gauss_Lobatto;
