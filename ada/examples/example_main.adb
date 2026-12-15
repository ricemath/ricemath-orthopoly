with Ada.Text_IO;
with Orthopoly_Example;

procedure Example_Main is
   procedure Write (Line : String);
   procedure Write (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Write;
begin
   Orthopoly_Example.Run (Write'Access);
end Example_Main;
