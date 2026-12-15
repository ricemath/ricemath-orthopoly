with Ricemath_Orthopoly;

--  Gauss rules from a three-term recurrence (Rust src/golub_welsch.rs).
--  All arrays have 'First = 0.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Golub_Welsch with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  The n = Nodes'Length nodes (rising) and weights of the Gauss rule of the
   --  monic recurrence x p(k) = p(k+1) + Alpha(k) p(k) + Beta(k) p(k-1);
   --  Beta (0) is the total mass. Units: none. Method: Golub and Welsch, the
   --  eigenvalues and first eigenvector row of the Jacobi matrix by implicit
   --  QL, then two Newton steps and Christoffel weights.
   --  Errors, in the order of the checks: Empty_Slice or Order_Too_Large
   --  (nodes); Length_Mismatch for weights, work, alpha, beta; Invalid_Input
   --  for a nonfinite alpha, then for a beta that is not finite and positive.
   --  All outputs stay unchanged for these. No_Convergence for a QL sweep
   --  limit (30 n), overflow, or a weight that is not finite and positive.
   procedure Gauss_From_Recurrence
     (Alpha, Beta          : Base.Real_Array;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre =>
       Alpha'First = 0
       and Beta'First = 0
       and Nodes'First = 0
       and Weights'First = 0
       and Work'First = 0;
end Ricemath_Orthopoly_Golub_Welsch;
