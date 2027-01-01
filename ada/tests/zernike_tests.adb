with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Floats;
with Ricemath_Orthopoly_Zernike;

package body Zernike_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;
   Item : constant Table := Read ("tests/fixtures/zernike.tsv");

   generic
      type Real is digits <>;
   package Replay_Check is
      procedure Run;
   end Replay_Check;

   package body Replay_Check is
      package Base is new Ricemath_Orthopoly (Real);
      package Z is new Ricemath_Orthopoly_Zernike (Base);
      package F is new Ricemath_Orthopoly_Floats (Real);
      use type Z.Normalisation;
      use type Z.Index_Order;
      Relative : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0e-3 else 1.0e-10);
      Absolute : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0e-4 else 1.0e-12);
      function Num (Row : Positive; Name : String) return Real;
      function Num (Row : Positive; Name : String) return Real is
      begin
         return Real (Numeric_Field (Item, Row, Name));
      end Num;
      procedure Close (Got, Want : Real; Context : String);
      procedure Close (Got, Want : Real; Context : String) is
      begin
         Assert
           (abs (Got - Want) <= abs Want * Relative + Absolute,
            Context & Real'Image (Got) & " expected" & Real'Image (Want));
      end Close;
      procedure Row_Check (Row : Positive);
      procedure Row_Check (Row : Positive) is
         Kind       : constant String := Field (Item, Row, "kind");
         N          : constant Natural := Natural (Num (Row, "n"));
         M          : constant Integer := Integer (Num (Row, "m"));
         X          : constant Real := Num (Row, "x");
         V          : Z.Gradient_Result;
         P          : Base.Derivative_Result;
         Rho, Theta : Real;
         Coeffs     :
           Base.Real_Array
             (7 .. 7 + Natural (Z.Zernike_Nm_To_Osa (N, M).Value)) :=
             [others => 0.0];
      begin
         if Real'Machine_Mantissa = 24 and then N > 10 then
            return;
         end if;
         if Kind = "rad" then
            P := Z.Zernike_Radial_With_Derivative (N, M, X);
            Assert (P.Success, "radial status");
            Close (P.Value, Num (Row, "y"), "radial");
            Close (P.Derivative, Num (Row, "v1"), "radial derivative");
            Assert
              (Z.Zernike_Radial (N, -M, X).Value = P.Value,
               "radial negative m");
         elsif Kind = "xy" then
            Rho := F.Hypot (X, Num (Row, "y"));
            Theta :=
              (if Rho = 0.0 then 0.0 else F.Math.Arctan (Num (Row, "y"), X));
            for Norm in Z.Normalisation loop
               V := Z.Zernike_With_Gradient (N, M, X, Num (Row, "y"), Norm);
               Assert (V.Success, "gradient status");
               Close
                 (V.Value,
                  Num (Row, (if Norm = Z.Unit then "v1" else "v4")),
                  "value");
               Close
                 (V.Dx,
                  Num (Row, (if Norm = Z.Unit then "v2" else "v5")),
                  "dx");
               Close
                 (V.Dy,
                  Num (Row, (if Norm = Z.Unit then "v3" else "v6")),
                  "dy");
               Close
                 (Z.Zernike (N, M, Rho, Theta, Norm).Value, V.Value, "polar");
            end loop;
         elsif Kind = "ms" then
            Coeffs (Coeffs'Last) := 1.0;
            Close
              (Z.Zernike_Rms_Total (Coeffs, Z.Osa, Z.Unit).Value**2,
               Num (Row, "y"),
               "mean square");
            Close
              (Z.Zernike_Rms (Coeffs, Z.Osa, Z.Unit).Value**2,
               (if N = 0 then 0.0 else Num (Row, "y")),
               "rms");
         end if;
      end Row_Check;
      procedure Indices;
      procedure Indices is
         Nm    : Z.Mode_Result;
         type Orders is array (Positive range <>) of Integer;
         Modes : constant Orders := [0, 2, -2];
      begin
         for J in Z.Index range 0 .. 2047 loop
            Nm := Z.Zernike_Osa_To_Nm (J);
            Assert (Nm.Success, "OSA status");
            Assert
              (Z.Zernike_Nm_To_Osa (Nm.N, Nm.M).Value = J, "OSA roundtrip");
            Nm := Z.Zernike_Noll_To_Nm (J + 1);
            Assert (Nm.Success, "Noll status");
            Assert
              (Z.Zernike_Nm_To_Noll (Nm.N, Nm.M).Value = J + 1,
               "Noll roundtrip");
         end loop;
         for M of Modes loop
            Nm :=
              Z.Zernike_Osa_To_Nm
                (Z.Zernike_Nm_To_Osa (Base.Max_Order, M).Value);
            Assert (Nm.N = Base.Max_Order and Nm.M = M, "large OSA");
            Nm :=
              Z.Zernike_Noll_To_Nm
                (Z.Zernike_Nm_To_Noll (Base.Max_Order, M).Value);
            Assert (Nm.N = Base.Max_Order and Nm.M = M, "large Noll");
         end loop;
         Assert (not Z.Zernike_Noll_To_Nm (0).Success, "Noll zero");
         Assert
           (not Z.Zernike_Osa_To_Nm (Z.Index'Last).Success, "large index");
         Assert (not Z.Zernike_Nm_To_Osa (1, Integer'First).Success, "m min");
      end Indices;
      procedure Fit_And_Sums;
      procedure Fit_And_Sums is
         Nc              : constant := 6;
         Coeffs          : constant Base.Real_Array (3 .. 3 + Nc - 1) :=
           [1.0, 0.25, -0.5, 0.125, 0.75, -0.25];
         Got             : Base.Real_Array (8 .. 8 + Nc - 1);
         Work            :
           Base.Real_Array (5 .. 5 + Z.Zernike_Fit_Work_Len (Nc));
         Xs, Ys, Values  : Base.Real_Array (10 .. 41);
         E               : Base.Error;
         V               : Z.Gradient_Result;
         P               : Base.Value_Result;
         W, Wx, Wy, X, Y : Real;
         Nm              : Z.Mode_Result;
      begin
         Assert (Z.Zernike_Fit_Work_Len (Nc) = (Nc + 1)**2, "work len");
         Assert
           (Z.Zernike_Fit_Work_Len (Natural'Last) = Natural'Last,
            "work saturates");
         for Order in Z.Index_Order loop
            for Norm in Z.Normalisation loop
               for K in 0 .. Xs'Length - 1 loop
                  X := 0.7 * F.Cos (Real (K)) * Real (K + 1) / 32.0;
                  Y := 0.7 * F.Sin (Real (K)) * Real (K + 1) / 32.0;
                  W := 0.0;
                  Wx := 0.0;
                  Wy := 0.0;
                  for I in 0 .. Nc - 1 loop
                     Nm :=
                       (if Order = Z.Osa
                        then Z.Zernike_Osa_To_Nm (Z.Index (I))
                        else Z.Zernike_Noll_To_Nm (Z.Index (I + 1)));
                     V := Z.Zernike_With_Gradient (Nm.N, Nm.M, X, Y, Norm);
                     W := W + Coeffs (Coeffs'First + I) * V.Value;
                     Wx := Wx + Coeffs (Coeffs'First + I) * V.Dx;
                     Wy := Wy + Coeffs (Coeffs'First + I) * V.Dy;
                  end loop;
                  V :=
                    Z.Zernike_Wavefront_With_Gradient
                      (Coeffs, Order, Norm, X, Y);
                  Close (V.Value, W, "sum");
                  Close (V.Dx, Wx, "sum dx");
                  Close (V.Dy, Wy, "sum dy");
                  P :=
                    Z.Zernike_Wavefront
                      (Coeffs,
                       Order,
                       Norm,
                       F.Hypot (X, Y),
                       F.Math.Arctan (Y, X));
                  Close (P.Value, W, "polar sum");
                  Xs (10 + K) := X;
                  Ys (10 + K) := Y;
                  Values (10 + K) := W;
               end loop;
               Z.Zernike_Fit (Order, Norm, Xs, Ys, Values, Got, Work, E);
               Assert (E.Kind = Ricemath_Orthopoly_Errors.Okay, "fit status");
               for I in 0 .. Nc - 1 loop
                  Close
                    (Got (Got'First + I), Coeffs (Coeffs'First + I), "fit");
               end loop;
            end loop;
         end loop;
      end Fit_And_Sums;
      procedure Guards;
      procedure Guards is
         E     : Base.Error;
         Xs    : Base.Real_Array (0 .. 7) := [others => 0.0];
         Got   : Base.Real_Array (0 .. 2) := [others => 99.0];
         Work  : Base.Real_Array (0 .. Z.Zernike_Fit_Work_Len (3) - 1);
         Empty : Base.Real_Array (1 .. 0);
      begin
         Assert (not Z.Zernike_Radial (2, 1, 0.5).Success, "parity");
         Assert (not Z.Zernike_Radial (0, 0, F.NaN).Success, "rho NaN");
         Assert (not Z.Zernike_Radial (0, 0, -0.1).Success, "rho range");
         Assert
           (not Z.Zernike (0, 0, 0.0, F.Infinity, Z.Unit).Success,
            "theta finite");
         Assert
           (not Z.Zernike_With_Gradient (0, 0, 1.0, 1.0, Z.Unit).Success,
            "disc");
         Assert (not Z.Zernike_Rms (Empty, Z.Osa, Z.Unit).Success, "empty");
         Z.Zernike_Fit (Z.Osa, Z.Unit, Xs, Xs, Xs, Got, Work (0 .. 1), E);
         Assert
           (E.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch,
            "short workspace");
         Assert (Got (0) = 99.0, "precheck unchanged");
         Z.Zernike_Fit (Z.Osa, Z.Unit, Xs, Xs, Xs, Got, Work, E);
         Assert
           (E.Kind = Ricemath_Orthopoly_Errors.Invalid_Input,
            "rank deficient");
         Xs (0) := F.NaN;
         Z.Zernike_Fit (Z.Osa, Z.Unit, Xs, Xs, Xs, Got, Work, E);
         Assert
           (E.Kind = Ricemath_Orthopoly_Errors.Invalid_Input, "invalid point");
      end Guards;
      procedure Run is
      begin
         --  Given oracle rows, when evaluated in either precision, then the
         --  Rust documented reference bounds hold for values and derivatives.
         for Row in 1 .. Row_Count (Item) loop
            Row_Check (Row);
         end loop;
         Indices;
         Fit_And_Sums;
         Guards;
      end Run;
   end Replay_Check;
   package F32 is new Replay_Check (Float);
   package F64 is new Replay_Check (Long_Float);

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      F32.Run;
      F64.Run;
   end Replay;
end Zernike_Tests;
