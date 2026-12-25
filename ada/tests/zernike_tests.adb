with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;
with Ricemath_Orthopoly_Zernike;

package body Zernike_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   pragma Style_Checks ("-s");  --  Test helpers have no separate spec.
   package Base is new Ricemath_Orthopoly (Long_Float);
   package Z is new Ricemath_Orthopoly_Zernike (Base);
   use type Z.Normalisation;

   function Near (Got, Want, Rel, Abs_Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= abs Want * Rel + Abs_Tol);

   function Col (K : Natural) return String
   is ("v" & Character'Val (48 + K));

   --  Given the oracle rows, when radial, polar, gradient and mean-square
   --  calls run, then they agree with the Rust test tolerance (1e-10
   --  relative, 1e-12 absolute; 1e-12 for the mean square).
   procedure Replay_Rows is
      Item : constant Table := Read ("tests/fixtures/zernike.tsv");
   begin
      for Row in 1 .. Row_Count (Item) loop
         declare
            Kind : constant String := Field (Item, Row, "kind");
            N    : constant Natural :=
              Natural (Numeric_Field (Item, Row, "n"));
            M    : constant Integer :=
              Integer (Numeric_Field (Item, Row, "m"));
         begin
            if Kind = "rad" then
               declare
                  Rho : constant Long_Float := Numeric_Field (Item, Row, "x");
                  R   : constant Long_Float := Numeric_Field (Item, Row, "y");
                  D   : constant Long_Float := Numeric_Field (Item, Row, "v1");
                  G   : constant Base.Derivative_Result :=
                    Z.Zernike_Radial_With_Derivative (N, M, Rho);
                  S   : constant Base.Value_Result :=
                    Z.Zernike_Radial (N, -M, Rho);
               begin
                  Assert (G.Success and S.Success, "rad ok");
                  Assert (G.Value = S.Value, "m and -m agree");
                  Assert
                    (Near (G.Value, R, 1.0e-10, 1.0e-12)
                     and Near (G.Derivative, D, 1.0e-10, 1.0e-12),
                     "rad row" & Row'Image);
               end;
            elsif Kind = "xy" then
               declare
                  X : constant Long_Float := Numeric_Field (Item, Row, "x");
                  Y : constant Long_Float := Numeric_Field (Item, Row, "y");
               begin
                  for Norm in Z.Normalisation loop
                     declare
                        Off : constant Natural :=
                          (if Norm = Z.Unit then 1 else 4);
                        G   : constant Z.Gradient_Result :=
                          Z.Zernike_With_Gradient (N, M, X, Y, Norm);
                        V1  : constant Long_Float :=
                          Numeric_Field (Item, Row, Col (Off));
                        V2  : constant Long_Float :=
                          Numeric_Field (Item, Row, Col (Off + 1));
                        V3  : constant Long_Float :=
                          Numeric_Field (Item, Row, Col (Off + 2));
                     begin
                        Assert (G.Success, "xy ok");
                        Assert
                          (Near (G.Value, V1, 1.0e-10, 1.0e-12)
                           and Near (G.Dx, V2, 1.0e-10, 1.0e-12)
                           and Near (G.Dy, V3, 1.0e-10, 1.0e-12),
                           "xy row" & Row'Image);
                     end;
                  end loop;
               end;
            elsif Kind = "ms" then
               declare
                  Osa : constant Z.Index_Result := Z.Nm_To_Osa (N, M);
                  C   : Base.Real_Array (0 .. Osa.J) := [others => 0.0];
               begin
                  C (Osa.J) := 1.0;
                  declare
                     U : constant Base.Value_Result :=
                       Z.Zernike_Rms_Total (C, Z.Osa, Z.Unit);
                     O : constant Base.Value_Result :=
                       Z.Zernike_Rms_Total (C, Z.Osa, Z.Orthonormal);
                  begin
                     Assert
                       (Near
                          (U.Value * U.Value,
                           Numeric_Field (Item, Row, "y"),
                           1.0e-12,
                           0.0),
                        "ms row" & Row'Image);
                     Assert (abs (O.Value - 1.0) < 1.0e-15, "orthonormal");
                  end;
               end;
            end if;
         end;
      end loop;
   end Replay_Rows;

   procedure Index_Maps is
   begin
      for J in 0 .. 999 loop
         declare
            A : constant Z.Order_Result := Z.Osa_To_Nm (J);
            B : constant Z.Order_Result := Z.Noll_To_Nm (J + 1);
         begin
            Assert (Z.Nm_To_Osa (A.N, A.M).J = J, "osa round trip");
            Assert (Z.Nm_To_Noll (B.N, B.M).J = J + 1, "noll round trip");
         end;
      end loop;
      Assert (Z.Osa_To_Nm (1).N = 1 and Z.Osa_To_Nm (1).M = -1, "osa 1");
      Assert (Z.Noll_To_Nm (5).N = 2 and Z.Noll_To_Nm (5).M = -2, "noll 5");
      Assert (Z.Noll_To_Nm (6).N = 2 and Z.Noll_To_Nm (6).M = 2, "noll 6");
   end Index_Maps;

   procedure Fit_And_Invalid is
      Known : constant Base.Real_Array (0 .. 5) :=
        [0.5, -0.3, 0.2, 0.1, -0.4, 0.25];
      Xs    : Base.Real_Array (0 .. 168);
      Ys    : Base.Real_Array (0 .. 168);
      Vals  : Base.Real_Array (0 .. 168);
      Count : Natural := 0;
      Got   : Base.Real_Array (0 .. 5) := [others => 0.0];
      Work  : Base.Real_Array (0 .. Z.Zernike_Fit_Work_Len (6) - 1);
      Fail  : Base.Error;
   begin
      for I in -6 .. 6 loop
         for K in -6 .. 6 loop
            declare
               X : constant Long_Float := Long_Float (I) / 7.0;
               Y : constant Long_Float := Long_Float (K) / 7.0;
            begin
               if X * X + Y * Y <= 1.0 then
                  Xs (Count) := X;
                  Ys (Count) := Y;
                  Vals (Count) :=
                    Z.Zernike_Wavefront_With_Gradient
                      (Known, Z.Osa, Z.Orthonormal, X, Y)
                      .Value;
                  Count := Count + 1;
               end if;
            end;
         end loop;
      end loop;
      Z.Zernike_Fit
        (Z.Osa,
         Z.Orthonormal,
         Xs (0 .. Count - 1),
         Ys (0 .. Count - 1),
         Vals (0 .. Count - 1),
         Got,
         Work,
         Fail);
      Assert (Fail.Kind = Ricemath_Orthopoly_Errors.Okay, "fit ok");
      for I in Known'Range loop
         Assert (abs (Got (I) - Known (I)) < 1.0e-10, "fit coefficient");
      end loop;
      Assert
        (abs (Z.Zernike_Rms ([3.0, 3.0, 4.0], Z.Osa, Z.Orthonormal).Value
              - 5.0)
         < 1.0e-14,
         "rms");
      Assert (Z.Zernike_Radial (3, 2, 0.5).Failure.Name = "m", "m parity");
      Assert (Z.Zernike (2, 0, 1.5, 0.0, Z.Unit).Failure.Name = "rho", "rho");
      Assert
        (Z.Zernike_With_Gradient (2, 0, 0.9, 0.9, Z.Unit).Failure.Name = "x",
         "disc");
      Assert (Z.Noll_To_Nm (0).Failure.Name = "j", "noll 0");
      Assert
        (Z.Zernike_Rms (Base.Real_Array'(1 .. 0 => 0.0), Z.Osa, Z.Unit)
           .Failure
           .Kind
         = Ricemath_Orthopoly_Errors.Empty_Slice,
         "empty");
      Z.Zernike_Fit
        (Z.Osa,
         Z.Unit,
         Xs (0 .. Count - 1),
         Ys (0 .. 2),
         Vals (0 .. Count - 1),
         Got,
         Work,
         Fail);
      Assert (Fail.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch, "length");
   end Fit_And_Invalid;

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_Rows;
      Index_Maps;
      Fit_And_Invalid;
      --  The example of docs/ada.md: R_2^0 (0.5) = -0.5.
      Assert
        (abs (Z.Zernike_Radial (2, 0, 0.5).Value + 0.5) < 1.0e-15,
         "documented example");
   end Replay;
end Zernike_Tests;
