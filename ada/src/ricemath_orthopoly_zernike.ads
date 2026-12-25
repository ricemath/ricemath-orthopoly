with Ricemath_Orthopoly;

--  Zernike polynomials for optics (Rust src/zernike.rs). N is the radial
--  order (at most Max_Order), M the azimuthal order, |M| <= N and N - |M|
--  even; M >= 0 is the cosine term and M < 0 the sine term. Rho is in
--  [0, 1] (radius in units of the disc radius), Theta is in radians, and
--  (X, Y) has Hypot (X, Y) <= 1. A coefficient, the wavefront and the rms
--  error share one unit. Unit gives R (1) = 1; Orthonormal gives mean square
--  1 on the disc (Noll). Index order Osa numbers from 0 (coefficient I is
--  OSA J = I); Noll numbers from 1 (coefficient I is Noll J = I + 1).
--  Errors: Order_Too_Large (n, j), Invalid_Input (m, rho, theta, x, y, j,
--  coeffs, values, points), Length_Mismatch (ys, values, work), Empty_Slice
--  (coeffs, xs). Nothing is written on error.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Zernike with
    SPARK_Mode => Off
    --  Float arithmetic is outside SPARK.
is
   type Normalisation is (Unit, Orthonormal);

   type Index_Order is (Osa, Noll);

   --  A value with its two partial derivatives.
   type Gradient_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value, Dx, Dy : Base.Real := 0.0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;

   --  A pair of orders (n, m).
   type Order_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            N : Natural := 0;
            M : Integer := 0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;

   --  One index.
   type Index_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            J : Natural := 0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;

   --  R_n^|m| (rho). Units: none. Errors: "n", "m", "rho".
   function Zernike_Radial
     (N : Natural; M : Integer; Rho : Base.Real) return Base.Value_Result;

   --  R_n^|m| (rho) and its derivative in rho.
   function Zernike_Radial_With_Derivative
     (N : Natural; M : Integer; Rho : Base.Real)
      return Base.Derivative_Result;

   --  Z_n^m (rho, theta).
   function Zernike
     (N     : Natural;
      M     : Integer;
      Rho   : Base.Real;
      Theta : Base.Real;
      Norm  : Normalisation) return Base.Value_Result;

   --  Z_n^m (x, y) and its partial derivatives in x and y.
   function Zernike_With_Gradient
     (N    : Natural;
      M    : Integer;
      X    : Base.Real;
      Y    : Base.Real;
      Norm : Normalisation) return Gradient_Result;

   function Osa_To_Nm (J : Natural) return Order_Result;
   function Nm_To_Osa (N : Natural; M : Integer) return Index_Result;
   function Noll_To_Nm (J : Natural) return Order_Result;
   function Nm_To_Noll (N : Natural; M : Integer) return Index_Result;

   --  Sum of Coeffs (i) * Z_i (rho, theta).
   function Zernike_Wavefront
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      Rho    : Base.Real;
      Theta  : Base.Real) return Base.Value_Result;

   --  The wavefront and its partial derivatives in x and y.
   function Zernike_Wavefront_With_Gradient
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      X      : Base.Real;
      Y      : Base.Real) return Gradient_Result;

   --  Work length that Zernike_Fit needs: (ncoeffs + 1)^2.
   function Zernike_Fit_Work_Len (Ncoeffs : Natural) return Natural
   is ((Ncoeffs + 1) * (Ncoeffs + 1));

   --  Least squares fit by Givens rotations (no normal equations).
   procedure Zernike_Fit
     (Order  : Index_Order;
      Norm   : Normalisation;
      Xs     : Base.Real_Array;
      Ys     : Base.Real_Array;
      Values : Base.Real_Array;
      Coeffs : in out Base.Real_Array;
      Work   : in out Base.Real_Array;
      Result : out Base.Error);

   --  Root mean square of the wavefront, piston left out.
   function Zernike_Rms
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result;

   --  Root mean square of the wavefront, piston kept.
   function Zernike_Rms_Total
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result;
end Ricemath_Orthopoly_Zernike;
