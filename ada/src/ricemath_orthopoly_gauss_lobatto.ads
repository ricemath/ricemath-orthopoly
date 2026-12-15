with Ricemath_Orthopoly;

--  Gauss-Lobatto and left Gauss-Radau rules for the Legendre weight on
--  [-1, 1] (Rust src/gauss_lobatto.rs). Nodes and weights are
--  dimensionless. All arrays have 'First = 0. Errors, in the order of the
--  checks: Empty_Slice or Order_Too_Large (nodes), Length_Mismatch
--  (weights). Both arrays stay unchanged then.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Gauss_Lobatto with
    SPARK_Mode => Off
    --  Float arithmetic and elementary functions are outside SPARK.
is
   --  Newton iteration that stays inside the open interval (-1, 1).
   --  Step_At gives one Newton step at x: the value to subtract from x.
   --  A seed that is not finite or not inside gives No_Convergence with
   --  Reason at once. So does a step that leaves the interval, or 64 steps
   --  without a step of at most 4 eps. A step error is returned as it is.
   procedure Interior_Newton
     (Seed    : Base.Real;
      Reason  : String;
      Step_At :
        not null access procedure
          (X : Base.Real; Step : out Base.Real; Result : out Base.Error);
      X       : out Base.Real;
      Result  : out Base.Error);

   --  Lobatto rule: both endpoints are nodes. Interior nodes are zeros of
   --  P'(n-1); end weight 2 / (n (n-1)), interior weight
   --  2 / (n (n-1) P(n-1)(x)^2). One node gives Invalid_Input (nodes).
   procedure Gauss_Lobatto_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;

   --  Radau rule: the left endpoint -1 is a node. Weight at -1 is 2 / n^2,
   --  other weights (1 - x) / (n^2 P(n-1)(x)^2).
   procedure Gauss_Radau_Legendre
     (Nodes, Weights : in out Base.Real_Array; Result : out Base.Error)
   with Pre => Nodes'First = 0 and Weights'First = 0;
end Ricemath_Orthopoly_Gauss_Lobatto;
