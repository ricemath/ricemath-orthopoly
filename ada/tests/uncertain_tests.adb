with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orthopoly_Chebyshev;
with Ricemath_Orthopoly_F64;
with Ricemath_Orthopoly_Gegenbauer;
with Ricemath_Orthopoly_Hermite;
with Ricemath_Orthopoly_Jacobi;
with Ricemath_Orthopoly_Laguerre;
with Ricemath_Orthopoly_Legendre;
with Ricemath_Orthopoly_Recurrence;
with Ricemath_Orthopoly_Uncertain;

package body Uncertain_Tests is
   package Base renames Ricemath_Orthopoly_F64;
   package U is new Ricemath_Orthopoly_Uncertain (Base);
   package Cheb is new Ricemath_Orthopoly_Chebyshev (Base);
   package Gegen is new Ricemath_Orthopoly_Gegenbauer (Base);
   package Herm is new Ricemath_Orthopoly_Hermite (Base);
   package Jac is new Ricemath_Orthopoly_Jacobi (Base);
   package Lag is new Ricemath_Orthopoly_Laguerre (Base);
   package Leg is new Ricemath_Orthopoly_Legendre (Base);
   package Rec is new Ricemath_Orthopoly_Recurrence (Base);
   use type U.Note_Kind;
   use type U.Input_Name;

   pragma Style_Checks ("-s");  --  Test helpers have no separate spec.

   Sigma : constant Long_Float := 0.01;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-9 * (1.0 + abs B));

   --  The Index-th comma separated number of Text.
   function Number (Text : String; Index : Positive) return Long_Float is
      First : Positive := Text'First;
      Count : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = ',' then
            if Count = Index then
               return Long_Float'Value (Text (First .. I - 1));
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Long_Float'Value (Text (First .. Text'Last));
   end Number;

   type Measured_List is array (1 .. 3) of U.Measured;

   --  Plain value, measured value and measured pair of the named function.
   procedure Evaluate
     (Name  : String;
      N     : Natural;
      M     : Measured_List;
      Plain : out Long_Float;
      Got   : out U.Result;
      Pair  : out U.Pair_Result) is
   begin
      if Name = "legendre_p" then
         Pair := U.Legendre_P_With_Derivative (N, M (1));
         Plain := Leg.Legendre_P (N, M (1).Value).Value;
         Got := U.Legendre_P (N, M (1));
      elsif Name = "chebyshev_t" then
         Pair := U.Chebyshev_T_With_Derivative (N, M (1));
         Plain := Cheb.Chebyshev_T (N, M (1).Value).Value;
         Got := U.Chebyshev_T (N, M (1));
      elsif Name = "chebyshev_u" then
         Pair := U.Chebyshev_U_With_Derivative (N, M (1));
         Plain := Cheb.Chebyshev_U (N, M (1).Value).Value;
         Got := U.Chebyshev_U (N, M (1));
      elsif Name = "hermite_h" then
         Pair := U.Hermite_H_With_Derivative (N, M (1));
         Plain := Herm.Hermite_H (N, M (1).Value).Value;
         Got := U.Hermite_H (N, M (1));
      elsif Name = "hermite_he" then
         Pair := U.Hermite_He_With_Derivative (N, M (1));
         Plain := Herm.Hermite_He (N, M (1).Value).Value;
         Got := U.Hermite_He (N, M (1));
      elsif Name = "laguerre_l" then
         Pair := U.Laguerre_L_With_Derivative (N, M (1));
         Plain := Lag.Laguerre_L (N, M (1).Value).Value;
         Got := U.Laguerre_L (N, M (1));
      elsif Name = "gen_laguerre_l" then
         Pair := U.Gen_Laguerre_L_With_Derivative (N, M (1), M (2));
         Plain := Lag.Gen_Laguerre_L (N, M (1).Value, M (2).Value).Value;
         Got := U.Gen_Laguerre_L (N, M (1), M (2));
      elsif Name = "gegenbauer_c" then
         Pair := U.Gegenbauer_C_With_Derivative (N, M (1), M (2));
         Plain := Gegen.Gegenbauer_C (N, M (1).Value, M (2).Value).Value;
         Got := U.Gegenbauer_C (N, M (1), M (2));
      else
         Pair := U.Jacobi_P_With_Derivative (N, M (1), M (2), M (3));
         Plain :=
           Jac.Jacobi_P (N, M (1).Value, M (2).Value, M (3).Value).Value;
         Got := U.Jacobi_P (N, M (1), M (2), M (3));
      end if;
   end Evaluate;

   procedure Check_Row (Line : String);
   procedure Check_Row (Line : String) is
      Stop  : array (0 .. 5) of Natural := [others => 0];
      Tabs  : Natural := 0;
      Plain : Long_Float;
      Got   : U.Result;
      Pair  : U.Pair_Result;
      M     : Measured_List := [others => U.Make (0.0, Sigma)];
   begin
      Stop (0) := Line'First - 1;
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Tabs := Tabs + 1;
            Stop (Tabs) := I;
         end if;
      end loop;
      declare
         Name  : constant String := Line (Line'First .. Stop (1) - 1);
         Kind  : constant String := Line (Stop (1) + 1 .. Stop (2) - 1);
         N     : constant Natural :=
           Natural'Value (Line (Stop (2) + 1 .. Stop (3) - 1));
         Ins   : constant String := Line (Stop (3) + 1 .. Stop (4) - 1);
         Grad  : constant String := Line (Stop (4) + 1 .. Line'Last);
         Count : constant Positive :=
           (if Name = "jacobi_p"
            then 3
            elsif Name in "gegenbauer_c" | "gen_laguerre_l"
            then 2
            else 1);
      begin
         for I in 1 .. Count loop
            M (I) := U.Make (Number (Ins, I), Sigma);
         end loop;
         Evaluate (Name, N, M, Plain, Got, Pair);
         Assert (U.Value (Got) = Plain, "value bits: " & Name);
         Assert (U.Value (Pair.Value) = Plain, "pair value: " & Name);
         declare
            Item : constant U.Result :=
              (if Kind = "deriv" then Pair.Derivative else Pair.Value);
            G    : constant U.Gradient := U.Gradient_Of (Item);
         begin
            for I in G'Range loop
               Assert
                 (Near (G (I), Number (Grad, I)),
                  "gradient: " & Name & " " & Kind & N'Image);
            end loop;
         end;
      end;
   end Check_Row;

   --  A recurrence row: the value and each gradient over the family
   --  parameters of alpha_k or beta_k, at the tolerance of the Rust test.
   function Is_Recurrence (Line : String) return Boolean
   is (Line'Length > 11
       and then Line (Line'First .. Line'First + 10) = "recurrence_");

   procedure Check_Recurrence_Row (Line : String);
   procedure Check_Recurrence_Row (Line : String) is
      Stop : array (0 .. 5) of Natural := [others => 0];
      Tabs : Natural := 0;
   begin
      Stop (0) := Line'First - 1;
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Tabs := Tabs + 1;
            Stop (Tabs) := I;
         end if;
      end loop;
      declare
         Name : constant String := Line (Line'First .. Stop (1) - 1);
         Kind : constant String := Line (Stop (1) + 1 .. Stop (2) - 1);
         K    : constant Natural :=
           Natural'Value (Line (Stop (2) + 1 .. Stop (3) - 1));
         Ins  : constant String := Line (Stop (3) + 1 .. Stop (4) - 1);
         Grad : constant String := Line (Stop (4) + 1 .. Line'Last);
         Is_J : constant Boolean :=
           Ada.Strings.Fixed.Index (Name, "jacobi") > 0;
         Is_G : constant Boolean :=
           Ada.Strings.Fixed.Index (Name, "gegenbauer") > 0;
         Fam  : constant Base.Family_Kind :=
           (if Is_J
            then Base.Jacobi
            elsif Is_G
            then Base.Gegenbauer
            else Base.Laguerre);
         P1   : constant U.Measured := U.Make (Number (Ins, 1), Sigma);
         P2   : constant U.Measured :=
           (if Is_J
            then U.Make (Number (Ins, 2), Sigma)
            else U.Make (0.0, 0.0));
         Got  : constant U.Coefficient_Pair :=
           U.Recurrence_Coefficients (Fam, K, P1, P2);
         Item : constant U.Result :=
           (if Name (Name'Last - 4 .. Name'Last) = "alpha"
            then Got.Alpha
            else Got.Beta);
         G    : constant U.Gradient := U.Gradient_Of (Item);
      begin
         if Kind = "value" then
            Assert (Near (U.Value (Item), Number (Grad, 1)), "value: " & Name);
         else
            for I in 1 .. (if Is_J then 2 else 1) loop
               Assert
                 (Near (G (G'First + I - 1), Number (Grad, I)),
                  "gradient: " & Name & " " & Kind & K'Image);
            end loop;
         end if;
      end;
   end Check_Recurrence_Row;

   procedure Reference (T : in out Test) is
      pragma Unreferenced (T);
      File       : Ada.Text_IO.File_Type;
      Rows       : Natural := 0;
      Recurrence : Natural := 0;
   begin
      --  Given the reference table, when each overload gets measured
      --  inputs, then the value is the plain result bit for bit and the
      --  gradient agrees with the reference.
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Is_Recurrence (Line) then
                  Check_Recurrence_Row (Line);
                  Recurrence := Recurrence + 1;
               else
                  Check_Row (Line);
                  Rows := Rows + 1;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows > 500, "rows read");
      Assert (Recurrence = 198, "recurrence rows replayed");
   end Reference;

   procedure Correlated_And_Exact (T : in out Test) is
      pragma Unreferenced (T);
      A     : constant U.Measured := U.Make (0.5, 0.1);
      X     : constant U.Measured := U.Make (0.3, 0.2);
      Corr  : constant U.Correlation :=
        [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
      Plain : constant U.Result := U.Gen_Laguerre_L (3, A, X);
      Tied  : constant U.Result := U.Gen_Laguerre_L (3, A, X, Corr);
      G     : constant U.Gradient := U.Gradient_Of (Tied);
      Free  : constant Long_Float := G (1)**2 * 0.01 + G (2)**2 * 0.04;
      Var   : constant Long_Float := Free + 2.0 * G (1) * G (2) * 0.02 * 0.5;
      Sure  : constant U.Result :=
        U.Gen_Laguerre_L (3, U.Exact (0.5), U.Exact (0.3));
      Half  : constant U.Result := U.Gen_Laguerre_L (3, U.Exact (0.5), X);
   begin
      --  Given correlated, partly exact and wholly exact inputs, when
      --  propagated, then the double sum is used and omitted correlation is
      --  the identity.
      Assert (Near (U.Std_Dev (Tied)**2, Var), "correlated variance");
      Assert (Near (U.Std_Dev (Plain)**2, Free), "identity variance");
      Assert (U.Std_Dev (Sure) = 0.0, "wholly exact");
      Assert (Near (U.Std_Dev (Half), abs G (2) * 0.2), "partly exact");
   end Correlated_And_Exact;

   procedure Invalid_Inputs (T : in out Test) is
      pragma Unreferenced (T);
      Seen : Natural := 0;

      procedure Call (Which : Positive);
      procedure Call (Which : Positive) is
         R : U.Result;
      begin
         case Which is
            when 1      =>
               R := U.Legendre_P (2, (0.5, -1.0));

            when 2      =>
               R := U.Legendre_P (2, (0.5, Base.Infinity));

            when 3      =>
               R := U.Legendre_P (2, (Base.Infinity, 0.1));

            when others =>
               R := U.Gen_Laguerre_L (2, (-2.0, 0.1), (0.5, 0.1));
         end case;
         Assert (not U.Available (R), "unreachable");
      end Call;
   begin
      --  Given a bad Std_Dev or a bad nominal input, when evaluated, then
      --  the exception names the cause.
      for Which in 1 .. 4 loop
         begin
            Call (Which);
         exception
            when E : U.Bad_Std_Dev =>
               Seen := Seen + 1;
               Assert
                 (Which <= 2
                  and then Ada.Strings.Fixed.Index
                             (Ada.Exceptions.Exception_Message (E),
                              "Std_Dev of x")
                           > 0,
                  "names Std_Dev");

            when U.Input_Error =>
               Seen := Seen + 1;
               Assert (Which >= 3, "core error");
         end;
      end loop;
      Assert (Seen = 4, "four failures reported");
   end Invalid_Inputs;

   procedure Range_Warning (T : in out Test) is
      pragma Unreferenced (T);
      Near_Edge : constant U.Result :=
        U.Gen_Laguerre_L (2, (-0.9, 0.1), (0.5, 0.0));
      Far       : constant U.Result :=
        U.Gen_Laguerre_L (2, (0.5, 0.1), (0.5, 0.0));
      Hole      : constant U.Result :=
        U.Gegenbauer_C (2, (0.05, 0.05), (0.5, 0.0));
   begin
      --  Given an interval that leaves its range, when evaluated, then the
      --  call succeeds and the note names the input.
      Assert (U.Available (Near_Edge), "succeeds");
      Assert (U.Note_Of (Near_Edge).Kind = U.Near_Limit, "near_limit");
      Assert (U.Note_Of (Near_Edge).Input = U.Alpha, "names alpha");
      Assert
        (Ada.Strings.Fixed.Index (U.Image (Near_Edge), "near_limit: alpha")
         > 0,
         "image shows the note");
      Assert (U.Note_Of (Far).Kind = U.No_Note, "no note inside the range");
      Assert (U.Note_Of (Hole).Input = U.Lambda, "lambda = 0 corner");
   end Range_Warning;

   procedure Unavailable (T : in out Test) is
      pragma Unreferenced (T);
      Lost : Boolean := False;
   begin
      --  Given an overflowing recurrence, when every output is lost, then
      --  the call raises.
      begin
         declare
            R : constant U.Result := U.Hermite_H (2000, (1.0E3, 1.0));
         begin
            Lost := not U.Available (R);
         end;
      exception
         when U.All_Unavailable =>
            Lost := True;
      end;
      Assert (Lost, "overflow reported");
   end Unavailable;
   procedure Recurrence_Gradient (T : in out Test) is
      pragma Unreferenced (T);
      H    : constant Long_Float := 1.0E-6;
      type Case_Row is record
         Kind : Base.Family_Kind;
         K    : Natural;
         A, B : Long_Float;
      end record;
      Rows : constant array (1 .. 7) of Case_Row :=
        [(Base.Laguerre, 0, 0.7, 0.0),
         (Base.Laguerre, 3, 0.7, 0.0),
         (Base.Gegenbauer, 0, 1.3, 0.0),
         (Base.Gegenbauer, 1, 1.3, 0.0),
         (Base.Gegenbauer, 4, 1.3, 0.0),
         (Base.Jacobi, 0, 0.4, 1.1),
         (Base.Jacobi, 5, 0.4, 1.1)];
   begin
      --  Given family parameters with a Std_Dev, when the coefficients are
      --  measured, then values equal the plain call and gradients match
      --  central differences.
      for R of Rows loop
         declare
            P1     : constant U.Measured := (R.A, 0.01);
            P2     : constant U.Measured := (R.B, 0.02);
            Got    : constant U.Coefficient_Pair :=
              U.Recurrence_Coefficients (R.Kind, R.K, P1, P2);
            function Item (A, B : Long_Float) return Base.Family
            is (case R.Kind is
                  when Base.Laguerre   => (Base.Laguerre, A),
                  when Base.Gegenbauer => (Base.Gegenbauer, A),
                  when others          => (Base.Jacobi, A, B));
            Plain  : constant Rec.Pair_Result :=
              Rec.Recurrence_Coefficients (Item (R.A, R.B), R.K);
            Up, Dn : Rec.Pair_Result;
            GA     : constant U.Gradient := U.Gradient_Of (Got.Alpha);
            GB     : constant U.Gradient := U.Gradient_Of (Got.Beta);
         begin
            Assert (U.Value (Got.Alpha) = Plain.Alpha, "alpha value");
            Assert (U.Value (Got.Beta) = Plain.Beta, "beta value");
            for I in GA'Range loop
               Up :=
                 Rec.Recurrence_Coefficients
                   (Item
                      (R.A + (if I = 1 then H else 0.0),
                       R.B + (if I = 2 then H else 0.0)),
                    R.K);
               Dn :=
                 Rec.Recurrence_Coefficients
                   (Item
                      (R.A - (if I = 1 then H else 0.0),
                       R.B - (if I = 2 then H else 0.0)),
                    R.K);
               Assert
                 (abs (GA (I) - (Up.Alpha - Dn.Alpha) / (2.0 * H))
                  <= 1.0E-5 * (1.0 + abs GA (I)),
                  "alpha gradient");
               Assert
                 (abs (GB (I) - (Up.Beta - Dn.Beta) / (2.0 * H))
                  <= 1.0E-5 * (1.0 + abs GB (I)),
                  "beta gradient");
            end loop;
         end;
      end loop;
   end Recurrence_Gradient;

   procedure Recurrence_Invalid (T : in out Test) is
      pragma Unreferenced (T);
      Seen : Natural := 0;
   begin
      --  Given a bad Std_Dev, an out of range parameter or a seam
      --  parameter, when measured, then the same exceptions as the other
      --  uncertain functions are raised.
      begin
         declare
            R : constant U.Coefficient_Pair :=
              U.Recurrence_Coefficients (Base.Laguerre, 2, (0.5, -1.0));
         begin
            Assert (not U.Available (R.Alpha), "unreachable");
         end;
      exception
         when U.Bad_Std_Dev =>
            Seen := Seen + 1;
      end;
      begin
         declare
            R : constant U.Coefficient_Pair :=
              U.Recurrence_Coefficients
                (Base.Jacobi, 2, (-2.0, 0.1), (0.5, 0.1));
         begin
            Assert (not U.Available (R.Alpha), "unreachable");
         end;
      exception
         when U.Input_Error =>
            Seen := Seen + 1;
      end;
      begin
         declare
            R : constant U.Coefficient_Pair :=
              U.Recurrence_Coefficients (Base.Gegenbauer, 2, (0.0, 0.1));
         begin
            Assert (not U.Available (R.Alpha), "unreachable");
         end;
      exception
         when U.Input_Error =>
            Seen := Seen + 1;
      end;
      Assert (Seen = 3, "three failures reported");
   end Recurrence_Invalid;
end Uncertain_Tests;
