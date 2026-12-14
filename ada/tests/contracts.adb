with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Orthopoly.Single;
with Ricemath_Orthopoly.Double;

package body Contracts is
   use AUnit.Assertions;
   use Ricemath_Orthopoly;

   procedure Error_Text (T : in out Test) is
      pragma Unreferenced (T);
   begin
      --  Given each Rust error, when displayed, then its text agrees.
      Assert
        (Display ((Invalid_Input, 1, 14, "x", "must be finite"))
         = "invalid input x: must be finite",
         "invalid input");
      Assert
        (Display ((Order_Too_Large, 1, 0, "n", "", 9, 8))
         = "n = 9 is above the limit 8",
         "order limit");
      Assert
        (Display ((Length_Mismatch, 7, 0, "weights", "", 4, 3))
         = "slice weights has length 3, it must have length 4",
         "length");
      Assert
        (Display ((Empty_Slice, 3, 0, "out", "")) = "slice out is empty",
         "empty slice");
      Assert
        (Display ((No_Convergence, 0, 2, "", "QL")) = "no convergence: QL",
         "iteration");
      Assert
        (Display ((Order_Too_Large, 0, 0, "", "", 0, 0))
         = " = 0 is above the limit 0",
         "zero has no leading blank");
      Assert
        (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty fields");
   end Error_Text;

   procedure Constants (T : in out Test) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then it equals Cargo.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version");
      Assert (Max_Order = 2**20 and Batch_Chunk = 64, "integer constants");
      --  Given both instances, when constants are read, then Rust agrees.
      Assert (Single.Zero = 0.0 and Single.One = 1.0, "f32 zero/one");
      Assert (Single.Two = 2.0 and Single.Half = 0.5, "f32 two/half");
      Assert (Double.Zero = 0.0 and Double.One = 1.0, "f64 zero/one");
      Assert (Double.Two = 2.0 and Double.Half = 0.5, "f64 two/half");
      Assert (Single.Pi = Float (Long_Float'(3.141592653589793)), "f32 pi");
      Assert (Double.Pi = 3.141592653589793, "f64 pi");
      Assert (Single.Epsilon = 2.0**(-23), "f32 epsilon");
      Assert (Double.Epsilon = 2.0**(-52), "f64 epsilon");
      Assert (Single.Max = Float'Last, "f32 max");
      Assert (Double.Max = Long_Float'Last, "f64 max");
      Assert (Single.Min_Positive = 2.0**(-126), "f32 min normal");
      Assert (Double.Min_Positive = 2.0**(-1022), "f64 min normal");
      Assert (Single.Mantissa_Digits = 24, "f32 significand");
      Assert (Double.Mantissa_Digits = 53, "f64 significand");
      Assert (Single.Infinity > Single.Max, "f32 infinity");
      Assert (Double.Infinity > Double.Max, "f64 infinity");
   end Constants;
end Contracts;
