with AUnit.Assertions;
with AUnit.Test_Cases.Registration;
with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Fftlog_Example;

package body Ricemath_Fftlog_Docs_Tests is
   use Ada.Strings.Unbounded;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   --  The public subprograms of the units. Each needs a section.
   Names : constant array (1 .. 22) of access constant String :=
     [new String'("Ln_Gamma"),
      new String'("Coefficients"),
      new String'("Low_Ringing_Offset"),
      new String'("Log_Grid"),
      new String'("Reciprocal_Center"),
      new String'("Fht_Scratch_Len"),
      new String'("Fht"),
      new String'("Ifht"),
      new String'("Scratch_Len"),
      new String'("Mellin"),
      new String'("Inverse_Mellin"),
      new String'("Hankel_Ogata"),
      new String'("Bessel_J"),
      new String'("Spherical_Bessel"),
      new String'("Ispherical_Bessel"),
      new String'("Fht_U_Scratch_Len"),
      new String'("Fht_U"),
      new String'("Ifht_U"),
      new String'("Spherical_Bessel_U"),
      new String'("Ispherical_Bessel_U"),
      new String'("Mellin_U"),
      new String'("Amplitude_Phase_Std")];

   Labels : constant array (1 .. 7) of access constant String :=
     [new String'("**In plain words:**"),
      new String'("**Call:**"),
      new String'("**Inputs:**"),
      new String'("**Result:**"),
      new String'("**Errors:**"),
      new String'("**Example:**"),
      new String'("**Method:**")];

   Fields : constant array (1 .. 7) of access constant String :=
     [new String'("long-description = "),
      new String'("website = ""https://ricemath.com/fftlog"""),
      new String'("authors = [""Kevin J. Rice""]"),
      new String'("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
      new String'("maintainers-logins = [""justanyone""]"),
      new String'("licenses = "),
      new String'("tags = [")];

   --  The whole text of a file of the repository, with a line feed after
   --  each line. The tests run from the root or from ada/tests.
   function Read (Path : String) return String is
      Full : constant String :=
        (if Ada.Directories.Exists (Path) then Path else "../../" & Path);
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Full);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read;

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   --  The part of Page that starts at heading Head and ends at the next one.
   function Section (Page, Head : String) return String is
      Start : constant Natural := Ada.Strings.Fixed.Index (Page, Head);
      Stop  : Natural;
   begin
      if Start = 0 then
         return "";
      end if;
      Stop :=
        Ada.Strings.Fixed.Index
          (Page, LF & "#", Start + Head'Length, Ada.Strings.Forward);
      return Page (Start .. (if Stop = 0 then Page'Last else Stop));
   end Section;

   procedure Test_Every_Function (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Page : constant String := Read ("docs/ada.md");
   begin
      for Name of Names loop
         declare
            Part : constant String := Section (Page, "### `" & Name.all & "`");
         begin
            AUnit.Assertions.Assert
              (Part /= "", "docs/ada.md has no section for " & Name.all);
            for Label of Labels loop
               AUnit.Assertions.Assert
                 (Has (Part, Label.all),
                  "section " & Name.all & " lacks " & Label.all);
            end loop;
         end;
      end loop;
      AUnit.Assertions.Assert
        (Has (Page, "<!-- user-page -->")
         and then Has (Page, "https://justanyone.com"),
         "docs/ada.md lacks its footer");
   end Test_Every_Function;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page   : constant String := Read ("docs/ada.md");
      Source : constant String :=
        Read ("ada/examples/ricemath_fftlog_example.adb");
      Output : constant String := Ricemath_Fftlog_Example.Run;
      First  : Positive := Output'First;
   begin
      AUnit.Assertions.Assert
        (Has (Page, "```ada" & LF & Source & "```"),
         "the program in docs/ada.md differs from the example file");
      for J in Output'Range loop
         if Output (J) = LF then
            declare
               Line : constant String := Output (First .. J - 1);
            begin
               AUnit.Assertions.Assert
                 (Has (Page, LF & Line & LF),
                  "docs/ada.md lacks the printed line: " & Line);
            end;
            First := J + 1;
         end if;
      end loop;
   end Test_Example;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Text  : constant String := Read ("ada/alire.toml");
      Start : constant Natural :=
        Ada.Strings.Fixed.Index (Text, "description = """);
      Stop  : constant Natural :=
        Ada.Strings.Fixed.Index (Text, """" & LF, Start + 15);
   begin
      for Field of Fields loop
         AUnit.Assertions.Assert
           (Has (Text, Field.all), "ada/alire.toml lacks " & Field.all);
      end loop;
      AUnit.Assertions.Assert
        (Start > 0 and then Stop > Start, "no description");
      AUnit.Assertions.Assert
        (Stop - (Start + 15) <= 72, "the description is longer than 72");
   end Test_Alire;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Every_Function'Access, "every function has a section");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Example'Access, "the example equals the page");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Alire'Access, "the Alire fields");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("docs");
   end Name;
end Ricemath_Fftlog_Docs_Tests;
