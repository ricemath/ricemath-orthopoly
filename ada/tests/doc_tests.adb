with Ada.Containers.Vectors;
with Ada.Directories;       use Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with Orthopoly_Example;

package body Doc_Tests is
   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Lines is Line_Vectors.Vector;

   Output : Lines;

   function Read_Lines (Path : String) return Lines;
   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Line (Item : Lines; Index : Positive) return String
   is (To_String (Item.Element (Index)));

   --  Index of the first line at or after From that equals Text, or 0.
   function Find (Item : Lines; From : Positive; Text : String) return Natural;
   function Find (Item : Lines; From : Positive; Text : String) return Natural
   is
   begin
      for I in From .. Natural (Item.Length) loop
         if Line (Item, I) = Text then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   procedure Collect (Text : String);
   procedure Collect (Text : String) is
   begin
      Output.Append (To_Unbounded_String (Text));
   end Collect;

   procedure Example (T : in out Test) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read_Lines ("docs/ada.md");
      Source : constant Lines :=
        Read_Lines ("ada/examples/orthopoly_example.adb");
      Head   : constant Natural := Find (Doc, 1, "## Example");
      Code   : constant Natural := Find (Doc, Head + 1, "```ada");
      First  : constant Natural :=
        Find (Source, 1, "   --  begin example") + 1;
      Last   : constant Natural := Find (Source, 1, "   --  end example") - 1;
      Marker : constant Natural :=
        Find
          (Doc,
           Head + 1,
           "<!-- expected output of ada/examples/orthopoly_example.adb -->");
   begin
      Assert (Head > 0 and Code > 0 and Marker > 0, "example section");
      --  Given the example file, when read, then the document has its code.
      for I in First .. Last loop
         declare
            Expected : constant String := Line (Source, I);
         begin
            Assert
              (Line (Doc, Code + I - First + 1)
               = Expected (Expected'First + 3 .. Expected'Last),
               "docs/ada.md example code, source line" & I'Image);
         end;
      end loop;
      Assert (Line (Doc, Code + Last - First + 2) = "```", "example code end");
      --  Given the program, when it runs, then each line is in the document.
      Orthopoly_Example.Run (Collect'Access);
      for I in 1 .. Natural (Output.Length) loop
         Assert
           (Line (Doc, Marker + 1 + I) = Line (Output, I),
            "docs/ada.md output line" & Natural'Image (Marker + 1 + I));
      end loop;
      Assert
        (Line (Doc, Marker + 2 + Natural (Output.Length)) = "```",
         "docs/ada.md output has more lines than the program");
   end Example;

   function Has (Item : Lines; Prefix : String) return Boolean;
   function Has (Item : Lines; Prefix : String) return Boolean is
   begin
      for I in 1 .. Natural (Item.Length) loop
         if Ada.Strings.Fixed.Head (Line (Item, I), Prefix'Length) = Prefix
         then
            return True;
         end if;
      end loop;
      return False;
   end Has;

   procedure Alire (T : in out Test) is
      pragma Unreferenced (T);
      Item   : constant Lines := Read_Lines ("ada/alire.toml");
      Fields : constant array (1 .. 8) of Unbounded_String :=
        [To_Unbounded_String ("description = """),
         To_Unbounded_String ("long-description = """),
         To_Unbounded_String ("website = ""https://ricemath.com/orthopoly"""),
         To_Unbounded_String ("authors = [""Kevin J. Rice""]"),
         To_Unbounded_String
           ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         To_Unbounded_String ("maintainers-logins = [""justanyone""]"),
         To_Unbounded_String ("licenses = "),
         To_Unbounded_String ("tags = [")];
   begin
      --  Given alire.toml, when read, then each index field is present.
      for Field of Fields loop
         Assert (Has (Item, To_String (Field)), To_String (Field));
      end loop;
      --  Given the description line, then it has at most 72 characters.
      for I in 1 .. Natural (Item.Length) loop
         if Ada.Strings.Fixed.Head (Line (Item, I), 15) = "description = """
         then
            Assert (Line (Item, I)'Length - 16 <= 72, "description length");
         end if;
      end loop;
   end Alire;

   procedure Check_Spec (Doc : Lines; Path : String);
   procedure Check_Spec (Doc : Lines; Path : String) is
      Spec   : constant Lines := Read_Lines (Path);
      Labels : constant array (1 .. 4) of Unbounded_String :=
        [To_Unbounded_String ("**Ada call:**"),
         To_Unbounded_String ("**Units:**"),
         To_Unbounded_String ("**Errors:**"),
         To_Unbounded_String ("**Example:**")];
   begin
      for I in 1 .. Natural (Spec.Length) loop
         declare
            Text : constant String := Line (Spec, I);
            Head : constant Natural :=
              (if Ada.Strings.Fixed.Head (Text, 13) = "   procedure "
               then 14
               elsif Ada.Strings.Fixed.Head (Text, 12) = "   function "
               then 13
               else 0);
         begin
            if Head > 0 then
               declare
                  Stop : Natural := Head;
               begin
                  while Stop <= Text'Last
                    and then Text (Stop) not in ' ' | ';' | '('
                  loop
                     Stop := Stop + 1;
                  end loop;
                  declare
                     Name  : constant String := Text (Head .. Stop - 1);
                     Where : constant Natural := Find (Doc, 1, "### " & Name);
                  begin
                     Assert (Where > 0, Name & " has no section");
                     for Label of Labels loop
                        declare
                           Found : Boolean := False;
                           J     : Positive := Where + 1;
                        begin
                           while J <= Natural (Doc.Length)
                             and then Ada.Strings.Fixed.Head (Line (Doc, J), 4)
                                      /= "### "
                           loop
                              if Ada.Strings.Fixed.Head
                                   (Line (Doc, J), Length (Label))
                                = To_String (Label)
                              then
                                 Found := True;
                              end if;
                              J := J + 1;
                           end loop;
                           Assert
                             (Found, Name & " lacks " & To_String (Label));
                        end;
                     end loop;
                  end;
               end;
            end if;
         end;
      end loop;
   end Check_Spec;

   procedure Functions (T : in out Test) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read_Lines ("docs/ada.md");
      Search : Search_Type;
      Item   : Directory_Entry_Type;
   begin
      --  Given each public spec, when scanned, then docs/ada.md has its
      --  functions, each with call, units, errors and example.
      Start_Search (Search, "ada/src", "ricemath_orthopoly_*.ads");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Item);
         declare
            Name : constant String := Simple_Name (Item);
         begin
            if Ada.Strings.Fixed.Index (Name, "_checks") = 0
              and then Ada.Strings.Fixed.Index (Name, "_uncertain") = 0
              and then Ada.Strings.Fixed.Index (Name, "_errors") = 0
              and then Ada.Strings.Fixed.Index (Name, "_floats") = 0
              and then Ada.Strings.Fixed.Index (Name, "_recur.") = 0
              and then Ada.Strings.Fixed.Index (Name, "_f32") = 0
              and then Ada.Strings.Fixed.Index (Name, "_f64") = 0
            then
               Check_Spec (Doc, Full_Name (Item));
            end if;
         end;
      end loop;
      End_Search (Search);
   end Functions;
end Doc_Tests;
