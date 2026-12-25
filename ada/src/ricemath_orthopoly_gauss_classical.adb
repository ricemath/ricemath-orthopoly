with Ricemath_Orthopoly_Checks;
with Ricemath_Orthopoly_Golub_Welsch;
with Ricemath_Orthopoly_Recurrence;

package body Ricemath_Orthopoly_Gauss_Classical is
   package Checks is new Ricemath_Orthopoly_Checks (Base);
   package Rec is new Ricemath_Orthopoly_Recurrence (Base);
   package Golub is new Ricemath_Orthopoly_Golub_Welsch (Base);

   --  Rust rule: slice checks, then the table, then the shared solver. The
   --  coefficient arrays are local so that an error leaves all outputs alone.
   procedure Rule
     (Item                 : Base.Family;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error);
   procedure Rule
     (Item                 : Base.Family;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error)
   is
      N : constant Natural := Nodes'Length;
   begin
      Result := Checks.Check_Slice ("nodes", N, 0);
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Len ("weights", Weights'Length, N);
      end if;
      if Checks.Is_Ok (Result) then
         Result := Checks.Check_Len ("work", Work'Length, N);
      end if;
      if not Checks.Is_Ok (Result) then
         return;
      end if;
      declare
         Alpha : Base.Real_Array (0 .. N - 1) := [others => Base.Zero];
         Beta  : Base.Real_Array (0 .. N - 1) := [others => Base.Zero];
      begin
         Rec.Recurrence_Table (Item, Alpha, Beta, Result);
         if Checks.Is_Ok (Result) then
            Golub.Gauss_From_Recurrence
              (Alpha, Beta, Nodes, Weights, Work, Result);
         end if;
      end;
   end Rule;

   procedure Gauss_Hermite
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule ((Kind => Base.Hermite_H), Nodes, Weights, Work, Result);
   end Gauss_Hermite;

   procedure Gauss_Hermite_E
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule ((Kind => Base.Hermite_He), Nodes, Weights, Work, Result);
   end Gauss_Hermite_E;

   procedure Gauss_Laguerre
     (Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule
        ((Kind => Base.Laguerre, Alpha => Base.Zero),
         Nodes,
         Weights,
         Work,
         Result);
   end Gauss_Laguerre;

   procedure Gauss_Gen_Laguerre
     (Alpha                : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule
        ((Kind => Base.Laguerre, Alpha => Alpha),
         Nodes,
         Weights,
         Work,
         Result);
   end Gauss_Gen_Laguerre;

   procedure Gauss_Gegenbauer
     (Lambda               : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule
        ((Kind => Base.Gegenbauer, Lambda => Lambda),
         Nodes,
         Weights,
         Work,
         Result);
   end Gauss_Gegenbauer;

   procedure Gauss_Jacobi
     (Alpha, Beta          : Base.Real;
      Nodes, Weights, Work : in out Base.Real_Array;
      Result               : out Base.Error) is
   begin
      Rule
        ((Kind => Base.Jacobi, Alpha => Alpha, Beta => Beta),
         Nodes,
         Weights,
         Work,
         Result);
   end Gauss_Jacobi;
end Ricemath_Orthopoly_Gauss_Classical;
