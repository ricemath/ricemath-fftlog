--  Test code: the reader of tests/fixtures/values.tsv and the replay helper.
--  The reader follows the Go reader: a line that starts with # is skipped,
--  the first other line holds the column names, and each next line must have
--  the same number of tab separated fields. The replay follows the Rust and
--  Go replays: a value passes when |got - want| <= factor * epsilon * scale.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Ricemath_Fftlog.Fixture is

   use type Ada.Strings.Unbounded.Unbounded_String;

   Fixture_Error : exception;
   --  The message names the file and the line: "path:line: text".

   package Text_Vectors is new
     Ada.Containers.Vectors (Positive, Ada.Strings.Unbounded.Unbounded_String);

   package Float_Vectors is new Ada.Containers.Vectors (Positive, Long_Float);

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Text_Vectors.Vector, Text_Vectors."=");

   type Table is record
      Columns : Text_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  One row of the file, as the Row of tests/common/mod.rs.
   type Fixture_Row is record
      Args        : Text_Vectors.Vector;
      Error_Text  : Ada.Strings.Unbounded.Unbounded_String;
      Value       : Ada.Strings.Unbounded.Unbounded_String;
      Scale       : Ada.Strings.Unbounded.Unbounded_String;
   end record;

   package Fixture_Row_Vectors is new
     Ada.Containers.Vectors (Positive, Fixture_Row);

   --  The path of the fixture file, seen from the repository root.
   Values_Path : constant String := "tests/fixtures/values.tsv";

   --  Read a fixture file. Raise Fixture_Error for a bad line.
   function Read (Path : String) return Table;

   --  The fields of Text, split at Sep.
   function Split (Text : String; Sep : Character) return Text_Vectors.Vector;

   --  The value of a field: a number, nan, inf or -inf.
   function Parse_Float (Field : String) return Long_Float;

   --  The items of a list with commas; empty items are dropped.
   function List (Text : String) return Float_Vectors.Vector;

   function Nan return Long_Float;
   function Inf return Long_Float;

   --  The rows of one function. Raise Fixture_Error when the function has no
   --  row, or a row has no argument, or has both an error and a value.
   function Rows (T : Table; Function_Name : String)
     return Fixture_Row_Vectors.Vector;

   --  The result of a replay.
   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      Worst      : Long_Float := 0.0;
      Failed     : Text_Vectors.Vector;
   end record;

   --  Compare the values of one row with the limit Factor * Eps * Scale.
   procedure Compare
     (R      : in out Report;
      Row    : Fixture_Row;
      Got    : Float_Vectors.Vector;
      Factor : Long_Float;
      Eps    : Long_Float);

   --  Replay all rows of Function_Name. Run gives the values of a row, and
   --  false when the function gave an error.
   generic
      with function Run
        (Args : Text_Vectors.Vector; Values : out Float_Vectors.Vector)
         return Boolean;
   function Replay
     (T             : Table;
      Function_Name : String;
      Factor        : Long_Float;
      Eps           : Long_Float) return Report;

end Ricemath_Fftlog.Fixture;
