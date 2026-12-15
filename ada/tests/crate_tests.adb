with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orthopoly;
with Ricemath_Orthopoly_Errors;

package body Crate_Tests is
   procedure Contract (T : in out Test) is
      pragma Unreferenced (T);
      package F32 is new Ricemath_Orthopoly (Float);
      package F64 is new Ricemath_Orthopoly (Long_Float);
      use Ricemath_Orthopoly_Errors;
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then both instances agree.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & F32.Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found and then F32.Version = F64.Version, "Cargo version");
      --  Given every Error variant, when formatted, then Rust Display agrees.
      Assert
        (Text ((Invalid_Input, 1, 14, "x", "must be finite"))
         = "invalid input x: must be finite",
         "invalid input");
      Assert
        (Text ((Order_Too_Large, 1, 0, "n", "", 9, 8))
         = "n = 9 is above the limit 8",
         "order");
      Assert
        (Text ((Length_Mismatch, 7, 0, "weights", "", 4, 3))
         = "slice weights has length 3, it must have length 4",
         "length");
      Assert
        (Text ((Empty_Slice, 3, 0, "out", "")) = "slice out is empty",
         "empty");
      Assert
        (Text ((No_Convergence, 0, 9, "", "iteration"))
         = "no convergence: iteration",
         "convergence");
      Assert
        (Text ((Order_Too_Large, 0, 0, "", "", 0, Count'Last))
         = " = 0 is above the limit 18446744073709551615",
         "count bounds");
      --  Given both float types, when constants are read, then Rust agrees.
      Assert (F32.Max_Order = 2**20 and F64.Max_Order = 2**20, "order limit");
      Assert (F32.Batch_Chunk = 64 and F64.Batch_Chunk = 64, "batch chunk");
      Assert (F32.Zero = 0.0 and F64.Zero = 0.0, "zero");
      Assert (F32.One = 1.0 and F64.One = 1.0, "one");
      Assert (F32.Two = 2.0 and F64.Two = 2.0, "two");
      Assert (F32.Half = 0.5 and F64.Half = 0.5, "half");
      Assert
        (F32.Pi = Float (Long_Float'(3.141592653589793))
         and F64.Pi = 3.141592653589793,
         "pi");
      Assert
        (F32.Epsilon = 2.0**(-23) and F64.Epsilon = 2.0**(-52), "epsilon");
      Assert
        (F32.Max = (2.0 - 2.0**(-23)) * 2.0**127
         and F64.Max = (2.0 - 2.0**(-52)) * 2.0**1023,
         "max");
      Assert
        (F32.Min_Positive = 2.0**(-126) and F64.Min_Positive = 2.0**(-1022),
         "min positive");
      Assert (F32.Infinity > F32.Max and F64.Infinity > F64.Max, "infinity");
      Assert
        (F32.Mantissa_Digits = 24 and F64.Mantissa_Digits = 53, "mantissa");
   end Contract;
end Crate_Tests;
