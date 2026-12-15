--  The example program of docs/ada.md. A test keeps its code and its output
--  equal to the document.

package Orthopoly_Example is
   type Line_Writer is access procedure (Line : String);

   --  Write each output line of the example to Put.
   procedure Run (Put : not null Line_Writer);
end Orthopoly_Example;
