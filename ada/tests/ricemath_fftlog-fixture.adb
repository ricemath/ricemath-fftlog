with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Fftlog.Fixture is

   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Nan return Long_Float
   is (To_Float (16#7FF8_0000_0000_0000#));

   function Inf return Long_Float
   is (To_Float (16#7FF0_0000_0000_0000#));

   function Split (Text : String; Sep : Character) return Text_Vectors.Vector
   is
      Result : Text_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   function Parse_Float (Field : String) return Long_Float is
   begin
      if Field = "nan" then
         return Nan;
      elsif Field = "inf" then
         return Inf;
      elsif Field = "-inf" then
         return -Inf;
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Parse_Float;

   function List (Text : String) return Float_Vectors.Vector is
      Result : Float_Vectors.Vector;
      Items  : constant Text_Vectors.Vector := Split (Text, ',');
   begin
      for Item of Items loop
         if Length (Item) > 0 then
            Result.Append (Parse_Float (To_String (Item)));
         end if;
      end loop;
      return Result;
   end List;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line_No : Natural := 0;

      function Where return String
      is (Path & ":" & Image (Line_No));

      procedure Add_Line (Text : String) is
         Fields : constant Text_Vectors.Vector := Split (Text, ASCII.HT);
      begin
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         elsif Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Fields.Length /= Result.Columns.Length then
            raise Fixture_Error
              with
                Where
                & ":"
                & Natural'Image (Natural (Fields.Length))
                & " fields, expected"
                & Natural'Image (Natural (Result.Columns.Length));
         else
            Result.Rows.Append (Fields);
         end if;
      end Add_Line;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Line_No := Line_No + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
            Last : Natural := Text'Last;
         begin
            if Last >= Text'First and then Text (Last) = ASCII.CR then
               Last := Last - 1;
            end if;
            Add_Line (Text (Text'First .. Last));
         exception
            when Fixture_Error =>
               Ada.Text_IO.Close (File);
               raise;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Rows (T : Table; Function_Name : String)
     return Fixture_Row_Vectors.Vector
   is
      Result : Fixture_Row_Vectors.Vector;
   begin
      for Fields of T.Rows loop
         if To_String (Fields (1)) = Function_Name then
            declare
               Row : constant Fixture_Row :=
                 (Args       => Split (To_String (Fields (2)), ';'),
                  Error_Text => Fields (3),
                  Value      => Fields (4),
                  Scale      => Fields (5));
               Whole : constant Boolean :=
                 Length (Fields (2)) > 0
                 and then (Length (Row.Error_Text) = 0
                           or else Length (Row.Value) = 0);
            begin
               if not Whole or else Index (Row.Scale, ";") > 0 then
                  raise Fixture_Error
                    with Function_Name & ": row is not whole";
               end if;
               Result.Append (Row);
            end;
         end if;
      end loop;
      if Result.Is_Empty then
         raise Fixture_Error with "no fixture rows for " & Function_Name;
      end if;
      return Result;
   end Rows;

   procedure Compare
     (R      : in out Report;
      Row    : Fixture_Row;
      Got    : Float_Vectors.Vector;
      Factor : Long_Float;
      Eps    : Long_Float)
   is
      Want  : constant Float_Vectors.Vector := List (To_String (Row.Value));
      Limit : constant Long_Float :=
        Factor * Eps * Parse_Float (To_String (Row.Scale));
      Name  : constant String := To_String (Row.Args (1));
   begin
      if Got.Length /= Want.Length then
         R.Failed.Append
           (To_Unbounded_String
              (Name & ": wrong number of values"));
         return;
      end if;
      for I in 1 .. Positive (Got.Length) loop
         declare
            D : constant Long_Float := abs (Got (I) - Want (I));
         begin
            R.Worst := Long_Float'Max (R.Worst, D);
            if not (D <= Limit) then
               R.Failed.Append
                 (To_Unbounded_String
                    (Name & ": value" & Natural'Image (I) & " differs"));
               return;
            end if;
         end;
      end loop;
   end Compare;

   function Replay
     (T             : Table;
      Function_Name : String;
      Factor        : Long_Float;
      Eps           : Long_Float) return Report
   is
      Result : Report;
      Found  : constant Fixture_Row_Vectors.Vector := Rows (T, Function_Name);
   begin
      Result.Rows := Natural (Found.Length);
      for Row of Found loop
         declare
            Values : Float_Vectors.Vector;
            Ok     : constant Boolean := Run (Row.Args, Values);
            Name   : constant String := To_String (Row.Args (1));
         begin
            if Length (Row.Error_Text) > 0 then
               Result.Error_Rows := Result.Error_Rows + 1;
               if Ok then
                  Result.Failed.Append
                    (To_Unbounded_String
                       (Name & ": no error, want "
                        & To_String (Row.Error_Text)));
               end if;
            elsif not Ok then
               Result.Failed.Append
                 (To_Unbounded_String (Name & ": unexpected error"));
            else
               Compare (Result, Row, Values, Factor, Eps);
            end if;
         end;
      end loop;
      return Result;
   end Replay;

end Ricemath_Fftlog.Fixture;
