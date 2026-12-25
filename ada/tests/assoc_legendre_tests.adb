with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Assoc_Legendre;
with Ricemath_Orthopoly_Errors;

package body Assoc_Legendre_Tests is
   use type Ricemath_Orthopoly_Errors.Status_Kind;

   pragma Style_Checks ("-s");  --  Test helpers have no separate spec.
   package Base is new Ricemath_Orthopoly (Long_Float);
   package A is new Ricemath_Orthopoly_Assoc_Legendre (Base);
   use type A.Phase;
   use type Base.Real_Array;

   Pi : constant Long_Float := 3.141592653589793;

   function Column (K : A.Scheme) return String
   is (case K is
         when A.Plain       => "plain",
         when A.Orthonormal => "orthonormal",
         when A.Schmidt     => "schmidt");

   --  Given the oracle rows, when each function runs for both phases, then
   --  values and theta derivatives agree with the Rust test tolerance.
   procedure Replay_Rows is
      Item : constant Table := Read ("tests/fixtures/assoc_legendre.tsv");
   begin
      for Row in 1 .. Row_Count (Item) loop
         declare
            Kind  : constant String := Field (Item, Row, "kind");
            L     : constant Natural :=
              Natural (Numeric_Field (Item, Row, "l"));
            M     : constant Natural :=
              Natural (Numeric_Field (Item, Row, "m"));
            Arg   : constant Long_Float :=
              (if Field (Item, Row, "arg") = "pi"
               then Pi
               else Numeric_Field (Item, Row, "arg"));
            Slack : constant Long_Float :=
              (if L >= 200 and then (Kind = "dth" or else abs Arg > 0.99)
               then 50.0
               else 1.0);
         begin
            for Order in A.Phase loop
               for K in A.Scheme loop
                  declare
                     Text : constant String := Field (Item, Row, Column (K));
                     Sgn  : constant Long_Float :=
                       (if Order = A.Omitted and then M mod 2 = 1
                        then -1.0
                        else 1.0);
                     Got  : Long_Float;
                  begin
                     if Text /= "NA" then
                        if Kind = "val" then
                           Got :=
                             A.Assoc_Legendre_P (K, L, M, Arg, Order).Value;
                        else
                           Got :=
                             A.Assoc_Legendre_P_With_Dtheta
                               (K, L, M, Arg, Order)
                               .Derivative;
                        end if;
                        declare
                           Want : constant Long_Float :=
                             Numeric_Field (Item, Row, Column (K)) * Sgn;
                        begin
                           Assert
                             (abs (Got - Want)
                              <= (abs Want * 2.0e-11 + 1.0e-14) * Slack,
                              "row" & Row'Image & " " & Kind);
                        end;
                     end if;
                  end;
               end loop;
            end loop;
         end;
      end loop;
   end Replay_Rows;

   procedure Invalid_Input is
      Out5   : Base.Real_Array (0 .. 4) := [others => 7.0];
      Failed : Base.Error;
   begin
      Assert
        (A.Assoc_Legendre_P (A.Plain, 3, 4, 0.5, A.Omitted).Failure.Name = "m",
         "m > l");
      Assert
        (A.Assoc_Legendre_P (A.Plain, 2, 1, 1.5, A.Omitted).Failure.Name = "x",
         "x range");
      Assert
        (A.Assoc_Legendre_P_With_Dtheta (A.Plain, 2, 1, -0.1, A.Omitted)
           .Failure
           .Name
         = "theta",
         "theta range");
      Assert
        (A.Real_Spherical_Harmonic (2, 1, 0.5, Base.Infinity, A.Omitted)
           .Failure
           .Name
         = "phi",
         "phi");
      Assert
        (A.Assoc_Legendre_P (A.Plain, Base.Max_Order + 1, 0, 0.5, A.Omitted)
           .Failure
           .Kind
         = Ricemath_Orthopoly_Errors.Order_Too_Large,
         "order");
      A.Assoc_Legendre_P_All (A.Plain, 2, 0.5, A.Omitted, Out5, Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and Out5 = [7.0, 7.0, 7.0, 7.0, 7.0],
         "length");
   end Invalid_Input;

   --  Given the all-table, when compared with single calls, then equal;
   --  the harmonics obey the sign rule.
   procedure Table_And_Harmonics is
      Table  : Base.Real_Array (0 .. 20);
      Failed : Base.Error;
   begin
      A.Assoc_Legendre_P_All
        (A.Orthonormal, 5, 0.3, A.Condon_Shortley, Table, Failed);
      Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "table");
      for L in 0 .. 5 loop
         for M in 0 .. L loop
            Assert
              (Table (L * (L + 1) / 2 + M)
               = A.Assoc_Legendre_P
                   (A.Orthonormal, L, M, 0.3, A.Condon_Shortley)
                   .Value,
               "same");
         end loop;
      end loop;
      declare
         Y  : constant A.Complex_Result :=
           A.Complex_Spherical_Harmonic (3, 2, 0.7, 1.1, A.Condon_Shortley);
         Yn : constant A.Complex_Result :=
           A.Complex_Spherical_Harmonic (3, -2, 0.7, 1.1, A.Condon_Shortley);
         R  : constant Base.Value_Result :=
           A.Real_Spherical_Harmonic (3, 2, 0.7, 1.1, A.Condon_Shortley);
      begin
         Assert
           (abs (Yn.Re - Y.Re) < 1.0e-14 and abs (Yn.Im + Y.Im) < 1.0e-14,
            "conjugate");
         Assert (abs (R.Value - 1.4142135623730951 * Y.Re) < 1.0e-14, "real");
      end;
   end Table_And_Harmonics;

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_Rows;
      --  The example of docs/ada.md: P_2^0 (0.5) = -0.125.
      Assert
        (A.Assoc_Legendre_P (A.Plain, 2, 0, 0.5, A.Condon_Shortley).Value
         = -0.125,
         "documented example");
      Invalid_Input;
      Table_And_Harmonics;
   end Replay;
end Assoc_Legendre_Tests;
