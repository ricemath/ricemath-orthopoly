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

   --  Rust tolerance: relative 2e-11 plus absolute 1e-14.
   function Close (Got, Want : Long_Float; Slack : Long_Float) return Boolean
   is (abs (Got - Want) <= Slack * (abs Want * 2.0e-11 + 1.0e-14));

   function Sign (Phase : A.Phase; M : Natural) return Long_Float
   is (if Phase = A.Omitted and then M mod 2 = 1 then -1.0 else 1.0);

   Item : constant Table := Read ("tests/fixtures/assoc_legendre.tsv");
   function Column_Name (K : Positive) return String
   is (case K is
         when 1      => "plain",
         when 2      => "orthonormal",
         when others => "schmidt");

   procedure Row_Check (Row : Positive) is
      Is_Value : constant Boolean := Field (Item, Row, "kind") = "val";
      L        : constant Natural := Natural (Numeric_Field (Item, Row, "l"));
      M        : constant Natural := Natural (Numeric_Field (Item, Row, "m"));
      Arg      : constant Long_Float :=
        (if Field (Item, Row, "arg") = "pi"
         then Base.Pi
         else Numeric_Field (Item, Row, "arg"));
      Slack    : constant Long_Float :=
        (if Is_Value
         then (if L >= 200 and then abs Arg > 0.99 then 50.0 else 1.0)
         else (if L >= 200 then 50.0 else 1.0));
   begin
      for Phase in A.Phase loop
         declare
            S                  : constant Long_Float := Sign (Phase, M);
            Plain, Ortho, Schm : Long_Float;
            Got                : array (1 .. 3) of Long_Float;
         begin
            if Is_Value then
               Got :=
                 [A.Assoc_Legendre_P (L, M, Arg, Phase).Value,
                  A.Assoc_Legendre_P_Orthonormal (L, M, Arg, Phase).Value,
                  A.Assoc_Legendre_P_Schmidt (L, M, Arg, Phase).Value];
            else
               Got :=
                 [A.Assoc_Legendre_P_With_Dtheta (L, M, Arg, Phase).Derivative,
                  A.Assoc_Legendre_P_Orthonormal_With_Dtheta (L, M, Arg, Phase)
                    .Derivative,
                  A.Assoc_Legendre_P_Schmidt_With_Dtheta (L, M, Arg, Phase)
                    .Derivative];
            end if;
            for K in Got'Range loop
               if Field (Item, Row, Column_Name (K)) /= "NA" then
                  Assert
                    (Close
                       (Got (K),
                        S * Numeric_Field (Item, Row, Column_Name (K)),
                        Slack),
                     "row" & Row'Image & " col" & K'Image);
               end if;
            end loop;
            Plain := Got (1);
            Ortho := Got (2);
            Schm := Got (3);
            Assert (Plain = Plain and Ortho = Ortho and Schm = Schm, "nan");
         end;
      end loop;
   end Row_Check;

   procedure Fill_And_Harmonics is
      Lmax   : constant := 12;
      Values : Base.Real_Array (0 .. (Lmax + 1) * (Lmax + 2) / 2 - 1);
      Failed : Base.Error;
      Re, Im : Long_Float;
   begin
      --  Given Rust fill_all_equals_the_single_calls, when ported, then equal.
      A.Assoc_Legendre_P_Orthonormal_All
        (Lmax, 0.3, A.Condon_Shortley, Values, Failed);
      Assert (Failed.Kind = Ricemath_Orthopoly_Errors.Okay, "fill");
      for L in 0 .. Lmax loop
         for M in 0 .. L loop
            Assert
              (Values (L * (L + 1) / 2 + M)
               = A.Assoc_Legendre_P_Orthonormal (L, M, 0.3, A.Condon_Shortley)
                   .Value,
               "all equals single");
         end loop;
      end loop;
      A.Assoc_Legendre_P_All (Lmax, 0.3, A.Omitted, Values, Failed);
      Assert
        (Values (4) = A.Assoc_Legendre_P (2, 1, 0.3, A.Omitted).Value,
         "plain all");
      A.Assoc_Legendre_P_Schmidt_All (Lmax, 0.3, A.Omitted, Values, Failed);
      Assert
        (Values (4) = A.Assoc_Legendre_P_Schmidt (2, 1, 0.3, A.Omitted).Value,
         "schmidt all");
      --  Given Rust errors, when ported, then names follow the same order.
      Assert
        (A.Assoc_Legendre_P (3, 4, 0.5, A.Omitted).Failure.Name = "m"
         and A.Assoc_Legendre_P (3, 1, 1.5, A.Omitted).Failure.Name = "x"
         and A.Assoc_Legendre_P_With_Dtheta (3, 1, 4.0, A.Omitted).Failure.Name
             = "theta"
         and A.Assoc_Legendre_P (Base.Max_Order + 1, 0, 0.5, A.Omitted)
               .Failure
               .Kind
             = Ricemath_Orthopoly_Errors.Order_Too_Large,
         "errors");
      A.Assoc_Legendre_P_All (Lmax, 0.3, A.Omitted, Values (0 .. 3), Failed);
      Assert
        (Failed.Kind = Ricemath_Orthopoly_Errors.Length_Mismatch
         and Failed.Name = "out",
         "length");
      --  Given Y_0^0, when evaluated, then it is 1 / sqrt (4 pi), real.
      A.Complex_Spherical_Harmonic
        (0, 0, 0.7, 0.2, A.Condon_Shortley, Re, Im, Failed);
      Assert
        (abs (Re - 0.282_094_791_773_878_14) < 1.0e-15 and Im = 0.0, "y00");
      --  Given Y_l^-m, when evaluated, then it is (-1)^m conj (Y_l^m).
      declare
         Pr, Pi_V, Nr, Ni : Long_Float;
      begin
         A.Complex_Spherical_Harmonic
           (3, 2, 0.9, 1.1, A.Condon_Shortley, Pr, Pi_V, Failed);
         A.Complex_Spherical_Harmonic
           (3, -2, 0.9, 1.1, A.Condon_Shortley, Nr, Ni, Failed);
         Assert
           (abs (Nr - Pr) < 1.0e-14 and abs (Ni + Pi_V) < 1.0e-14, "conj");
         Assert
           (abs (A.Real_Spherical_Harmonic (3, 2, 0.9, 1.1, A.Omitted).Value
                 - 1.414_213_562_373_095_1 * Pr)
            < 1.0e-14,
            "real");
      end;
      Assert
        (A.Real_Spherical_Harmonic (2, 3, 0.9, 1.1, A.Omitted).Failure.Name
         = "m",
         "harmonic order");
   end Fill_And_Harmonics;

   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
   begin
      --  Given the fixture rows, when replayed, then every row passes.
      for Row in 1 .. Row_Count (Item) loop
         Row_Check (Row);
      end loop;
      Assert (Row_Count (Item) > 800, "row count");
      Fill_And_Harmonics;
   end Replay;
end Assoc_Legendre_Tests;
