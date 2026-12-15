--  The example program of docs/ada.md. A test keeps its code and its output
--  equal to the document.

package Orthopoly_Example is

   --  Write each output line of the example to Put.
   procedure Run (Put : not null access procedure (Line : String));
end Orthopoly_Example;
