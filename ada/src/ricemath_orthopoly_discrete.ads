with Ricemath_Orthopoly;

--  Monic recurrence coefficients of a finite discrete measure with positive
--  weights (Rust src/discrete.rs). The measure is the sum of Weights (i) at
--  the points Nodes (i). Alpha (k) and Beta (k) are the coefficients of
--  p(k+1) = (x - Alpha (k)) p(k) - Beta (k) p(k-1), and Beta (0) is the total
--  mass. Units: Alpha has the unit of the nodes, Beta the weight times the
--  nodes squared to the power k. All arrays have 'First = 0 (as the Rust
--  slices). The caller owns the workspace, which has 2 * Nodes'Length items.
--  Errors, in the order of the checks: Empty_Slice or Order_Too_Large (nodes),
--  Length_Mismatch (weights, then beta, then alpha, then work), Invalid_Input
--  (weights: not finite and positive), Invalid_Input (nodes: not finite).
--  The Alpha and Beta arrays are written only when Result is Okay or, for
--  Stieltjes, No_Convergence.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Discrete with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  Stieltjes procedure in orthonormal form. No_Convergence means that a
   --  residual norm is not positive and finite (fewer support points than
   --  Alpha'Length).
   procedure Stieltjes
     (Nodes, Weights : Base.Real_Array;
      Alpha, Beta    : in out Base.Real_Array;
      Work           : in out Base.Real_Array;
      Result         : out Base.Error)
   with
     Pre =>
       Nodes'First = 0
       and Weights'First = 0
       and Alpha'First = 0
       and Beta'First = 0
       and Work'First = 0;
   --  Lanczos procedure with Givens rotations of the bordered matrix.
   procedure Lanczos
     (Nodes, Weights : Base.Real_Array;
      Alpha, Beta    : in out Base.Real_Array;
      Work           : in out Base.Real_Array;
      Result         : out Base.Error)
   with
     Pre =>
       Nodes'First = 0
       and Weights'First = 0
       and Alpha'First = 0
       and Beta'First = 0
       and Work'First = 0;
end Ricemath_Orthopoly_Discrete;
