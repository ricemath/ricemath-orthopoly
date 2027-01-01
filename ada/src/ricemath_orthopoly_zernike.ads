with Ricemath_Orthopoly;

--  Native float arithmetic is outside SPARK. Definitions and operation
--  order follow src/zernike.rs; arrays accept arbitrary lower bounds.

generic
   with package Base is new Ricemath_Orthopoly (<>);
package Ricemath_Orthopoly_Zernike with SPARK_Mode => Off is
   type Normalisation is (Unit, Orthonormal);
   type Index_Order is (Osa, Noll);
   subtype Index is Long_Long_Integer range 0 .. Long_Long_Integer'Last;
   type Index_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Index := 0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;
   type Mode_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            N : Natural := 0;
            M : Integer := 0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;
   type Gradient_Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value, Dx, Dy : Base.Real := 0.0;

         when False =>
            Failure : Base.Error;
      end case;
   end record;
   --  Dimensionless rho in [0,1]; |m| <= n and n - |m| even.
   function Zernike_Radial
     (N : Natural; M : Integer; Rho : Base.Real) return Base.Value_Result;
   function Zernike_Radial_With_Derivative
     (N : Natural; M : Integer; Rho : Base.Real) return Base.Derivative_Result;
   --  Theta in radians. Negative m selects sine, positive m cosine.
   function Zernike
     (N : Natural; M : Integer; Rho, Theta : Base.Real; Norm : Normalisation)
      return Base.Value_Result;
   --  Cartesian slopes, including at the origin; hypot(x,y) <= 1.
   function Zernike_With_Gradient
     (N : Natural; M : Integer; X, Y : Base.Real; Norm : Normalisation)
      return Gradient_Result;
   function Zernike_Nm_To_Osa (N : Natural; M : Integer) return Index_Result;
   function Zernike_Nm_To_Noll (N : Natural; M : Integer) return Index_Result;
   function Zernike_Osa_To_Nm (J : Index) return Mode_Result;
   function Zernike_Noll_To_Nm (J : Index) return Mode_Result;
   --  Coefficients start with piston, OSA index 0 or Noll index 1.
   function Zernike_Wavefront
     (Coeffs     : Base.Real_Array;
      Order      : Index_Order;
      Norm       : Normalisation;
      Rho, Theta : Base.Real) return Base.Value_Result;
   function Zernike_Wavefront_With_Gradient
     (Coeffs : Base.Real_Array;
      Order  : Index_Order;
      Norm   : Normalisation;
      X, Y   : Base.Real) return Gradient_Result;
   --  Saturates at Natural'Last when the workspace size cannot fit.
   function Zernike_Fit_Work_Len (Ncoeffs : Natural) return Natural;
   --  Streaming QR least squares. Work has at least (nc+1)^2 elements.
   --  Errors: sizes, too few points, invalid points/values, deficient rank.
   procedure Zernike_Fit
     (Order          : Index_Order;
      Norm           : Normalisation;
      Xs, Ys, Values : Base.Real_Array;
      Coeffs, Work   : in out Base.Real_Array;
      Result         : out Base.Error);
   --  Disc RMS, respectively excluding and including piston.
   function Zernike_Rms
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result;
   function Zernike_Rms_Total
     (Coeffs : Base.Real_Array; Order : Index_Order; Norm : Normalisation)
      return Base.Value_Result;
end Ricemath_Orthopoly_Zernike;
