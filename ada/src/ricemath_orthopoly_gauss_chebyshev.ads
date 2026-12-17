with Ricemath_Orthopoly;

--  Gauss-Chebyshev rules of the first and second kind in closed form
--  (Rust src/gauss_chebyshev.rs). Both procedures write the rule of
--  n = Nodes'Length points in rising order. Nodes are dimensionless
--  coordinates in [-1, 1]. Weights already include the weight function.
--  Errors, in the order of the checks: Empty_Slice or Order_Too_Large
--  (nodes), then Length_Mismatch (weights). Both arrays stay unchanged on an
--  error. All arrays have 'First = 0.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gauss_Chebyshev with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  Weight 1 / sqrt (1 - x^2). Node i (0-based) is
   --  cos ((2 i + 1) pi / (2 n)) with the sign flipped to rise (DLMF 3.5.22);
   --  every weight is pi / n.
   procedure Gauss_Chebyshev_T
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;

   --  Weight sqrt (1 - x^2). Node i is cos ((i + 1) pi / (n + 1)) and the
   --  weight is pi / (n + 1) sin^2 ((i + 1) pi / (n + 1)) (DLMF 3.5.23-24).
   procedure Gauss_Chebyshev_U
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;
end Ricemath_Orthopoly_Gauss_Chebyshev;
