with Ricemath_Orthopoly;

--  Classical Gauss rules from the family recurrence (Rust
--  src/gauss_classical.rs). Nodes and weights are dimensionless; the weights
--  include the weight function. All arrays have 'First = 0.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gauss_Classical with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  Each procedure writes the n = Nodes'Length nodes (rising) and weights.
   --  Work has the same length as Nodes and is scratch space.
   --  Errors, in the order of the checks: Empty_Slice or Order_Too_Large
   --  (nodes); Length_Mismatch for weights, then work; Invalid_Input for a
   --  family parameter that is not finite or not in its domain, or for a
   --  bad recurrence coefficient; No_Convergence for a failed iteration or a
   --  result that is not representable. Outputs stay unchanged for errors.

   --  Weight exp (-x^2) on the real line.
   procedure Gauss_Hermite
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;

   --  Weight exp (-x^2 / 2) on the real line.
   procedure Gauss_Hermite_E
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;

   --  Weight exp (-x) on [0, infinity).
   procedure Gauss_Laguerre
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;

   --  Weight x^Alpha exp (-x), Alpha > -1.
   procedure Gauss_Gen_Laguerre
     (Alpha                : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;

   --  Weight (1 - x^2)^(Lambda - 1/2), Lambda > -1/2 and not zero.
   procedure Gauss_Gegenbauer
     (Lambda               : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;

   --  Weight (1 - x)^Alpha (1 + x)^Beta, both above -1.
   procedure Gauss_Jacobi
     (Alpha, Beta          : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   with
     Pre => Nodes'First = 0 and Weights'First = 0 and Work'First = 0;
end Ricemath_Orthopoly_Gauss_Classical;
