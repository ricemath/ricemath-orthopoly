with Ricemath_Orthopoly;

--  Associated Legendre functions P_l^m(x) and spherical harmonics (Rust
--  src/assoc_legendre.rs). x = cos (theta) is in [-1, 1]; theta is the
--  colatitude in radians in [0, pi]; phi is the azimuth in radians. Phase
--  Condon_Shortley keeps the factor (-1)^m, Omitted leaves it out. The
--  table layout of the _All calls is Values (Values'First + l (l + 1) / 2 + m);
--  its length is (Lmax + 1)(Lmax + 2) / 2. Errors, in the order of the checks:
--  Order_Too_Large (l, lmax), Invalid_Input (m, x, theta, phi),
--  Length_Mismatch (out). Nothing is written on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Assoc_Legendre with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   type Phase is (Condon_Shortley, Omitted);

   type Scheme is (Plain, Orthonormal, Schmidt);

   type Complex_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Re, Im : Base.Real := 0.0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;

   --  P_l^m(x) in the scale of Kind. Units: none. Errors: "l", "m", "x".
   function Assoc_Legendre_P
     (Kind  : Scheme;
      L, M  : Natural;
      X     : Base.Real;
      Order : Phase) return Base.Value_Result;

   --  P_l^m(cos theta) and its derivative in theta; finite at both poles.
   function Assoc_Legendre_P_With_Dtheta
     (Kind  : Scheme;
      L, M  : Natural;
      Theta : Base.Real;
      Order : Phase) return Base.Derivative_Result;

   --  P_l^m(x) for all m <= l <= Lmax into Values (see the layout above).
   procedure Assoc_Legendre_P_All
     (Kind   : Scheme;
      Lmax   : Natural;
      X      : Base.Real;
      Order  : Phase;
      Values : in out Base.Real_Array;
      Result : out Base.Error);

   --  Y_l^m(theta, phi) as (Re, Im); M may be negative.
   function Complex_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Base.Real;
      Phi   : Base.Real;
      Order : Phase) return Complex_Result;

   --  Real spherical harmonic of degree l and order m.
   function Real_Spherical_Harmonic
     (L     : Natural;
      M     : Integer;
      Theta : Base.Real;
      Phi   : Base.Real;
      Order : Phase) return Base.Value_Result;
end Ricemath_Orthopoly_Assoc_Legendre;
