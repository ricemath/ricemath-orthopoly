with Ricemath_Orthopoly;

--  Associated Legendre functions P_l^m and spherical harmonics at one point
--  (Rust src/assoc_legendre.rs). x = cos (theta) is dimensionless; theta is
--  the colatitude and phi the azimuth, both in radians. Errors, in the order
--  of the checks: Order_Too_Large (l), Invalid_Input (m > l), then the
--  argument (x outside [-1, 1] or not finite, theta outside [0, pi], phi not
--  finite). The _All procedures check lmax, x, then the length of "out"
--  (Length_Mismatch) and write nothing on error. Index of P_l^m in "out":
--  l (l + 1) / 2 + m, counted from Values'First.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Assoc_Legendre with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   --  Whether the Condon-Shortley phase (-1)^m is part of P_l^m.
   type Phase is (Condon_Shortley, Omitted);

   --  Plain, orthonormal and Schmidt semi-normalised forms.
   function Assoc_Legendre_P
     (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;
   function Assoc_Legendre_P_Orthonormal
     (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;
   function Assoc_Legendre_P_Schmidt
     (L, M : Natural; X : Base.Real; Sign : Phase) return Base.Value_Result;

   --  Value and derivative in theta (finite at the poles); argument: theta.
   function Assoc_Legendre_P_With_Dtheta
     (L, M : Natural; Theta : Base.Real; Sign : Phase)
      return Base.Derivative_Result;
   function Assoc_Legendre_P_Orthonormal_With_Dtheta
     (L, M : Natural; Theta : Base.Real; Sign : Phase)
      return Base.Derivative_Result;
   function Assoc_Legendre_P_Schmidt_With_Dtheta
     (L, M : Natural; Theta : Base.Real; Sign : Phase)
      return Base.Derivative_Result;

   --  All degrees up to Lmax and orders up to the degree into Values.
   procedure Assoc_Legendre_P_All
     (Lmax   : Natural;
      X      : Base.Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error);
   procedure Assoc_Legendre_P_Orthonormal_All
     (Lmax   : Natural;
      X      : Base.Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error);
   procedure Assoc_Legendre_P_Schmidt_All
     (Lmax   : Natural;
      X      : Base.Real;
      Sign   : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error);

   --  Y_l^m (theta, phi) as (Re, Im); m is signed, |m| <= l.
   procedure Complex_Spherical_Harmonic
     (L      : Natural;
      M      : Integer;
      Theta  : Base.Real;
      Phi    : Base.Real;
      Sign   : Phase;
      Re, Im : out Base.Real;
      Result : out Base.Error);

   --  Real form: P for m = 0, sqrt (2) P cos (m phi) for m > 0 and
   --  sqrt (2) P sin (|m| phi) for m < 0.
   function Real_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Base.Real;
      Phi   : Base.Real;
      Sign  : Phase) return Base.Value_Result;
end Ricemath_Orthopoly_Assoc_Legendre;
