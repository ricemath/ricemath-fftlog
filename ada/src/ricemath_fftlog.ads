--  Ricemath_Fftlog: FFTLog and Hankel transforms. This package holds the
--  version and the error type. An error is a value, not an exception.

package Ricemath_Fftlog
  with SPARK_Mode => On
is

   Version : constant String := "0.1.0";

   type Error_Kind is (Invalid_Input, Length, Overflow, Write);

   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text is record
      Data : String (1 .. Max_Text) := [others => ' '];
      Last : Text_Length := 0;
   end record;

   --  The text of S, cut to Max_Text characters.
   function To_Text (S : String) return Text;

   --  The decimal digits of N, with no leading space.
   function Image (N : Natural) return String;

   --  The characters of T.
   function To_String (T : Text) return String
   is (T.Data (1 .. T.Last));

   --  The Rust Error enum, one variant for each kind.
   type Error (Kind : Error_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name   : Text;
            Input_Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural := 0;
            Found       : Natural := 0;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   --  The Rust Result<(), Error>: an error is a value, not an exception.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   Success : constant Outcome := (Ok => True);

   --  The outcome that holds the error E.
   function Failed (E : Error) return Outcome
   is (Ok => False, Failure => E);

   --  The Rust Display text of an error.
   function Error_Text (E : Error) return String
   with Post => Error_Text'Result'First = 1;

end Ricemath_Fftlog;
