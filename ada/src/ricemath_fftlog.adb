package body Ricemath_Fftlog
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the Image attribute of Natural is not in SPARK.

   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return
              To_String (E.Input_Name) & ": " & To_String (E.Input_Reason);

         when Length        =>
            return
              To_String (E.Length_Name)
              & ": length "
              & Image (E.Found)
              & ", expected "
              & Image (E.Expected);

         when Overflow      =>
            return To_String (E.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Error_Text;

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   function To_Text (S : String) return Text is
      N : constant Text_Length := Natural'Min (S'Length, Max_Text);
   begin
      return Result : Text do
         Result.Data (1 .. N) := S (S'First .. S'First + N - 1);
         Result.Last := N;
      end return;
   end To_Text;

end Ricemath_Fftlog;
