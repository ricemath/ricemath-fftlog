Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Fftlog

Module Program
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture
    Private Failures As Integer
    Private Const Eps As Double = 2.220446049250313E-16

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("numbers only", Sub() NumbersOnly(root))
        Run("array", Sub() ArrayForm(root))
        Run("structure", Sub() StructureForm(root))
        Run("single precision", AddressOf SinglePrecision)
        Run("standard deviation", AddressOf Measured)
        Run("rejected input", AddressOf Rejected)
        Run("page functions", Sub() PageFunctions(root))
        Console.WriteLine(If(Failures = 0, "VB TESTS GREEN", "VB TESTS FAILED: " & Failures))
        Return If(Failures = 0, 0, 1)
    End Function

    Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch failure As Exception
            Failures += 1
            Console.WriteLine("FAIL " & name & ": " & failure.Message)
        End Try
    End Sub

    Sub Check(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_fftlog.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Function Numbers(text As String) As Double()
        If text.Length = 0 Then Return New Double() {}
        Return text.Split(","c).Select(Function(x) Double.Parse(x, Inv)).ToArray()
    End Function

    Function Flatten(values As Complex()) As Double()
        Return values.SelectMany(Function(v) New Double() {v.Re, v.Im}).ToArray()
    End Function

    Sub Near(got As Double(), want As Double(), tolerance As Double, context As String)
        Check(got.Length = want.Length, context & " length")
        For i As Integer = 0 To got.Length - 1
            Check(Math.Abs(got(i) - want(i)) <= tolerance, context & " [" & i & "]: " & got(i) & " <> " & want(i))
        Next
    End Sub

    ' Rows of one function in the data that the C# tests replay.
    Function Rows(root As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv")).Skip(2)
            If line.Length = 0 Then Continue For
            Dim row As String() = line.Split(vbTab(0))
            If row(0) = name Then result.Add(row)
        Next
        Check(result.Count > 0, "no fixture rows for " & name)
        Return result
    End Function

    Function Scale(row As String()) As Double
        Return If(row(4).Length = 0, 1.0, Double.Parse(row(4), Inv))
    End Function

    Function Arg(row As String(), i As Integer) As Double
        Return Double.Parse(row(1).Split(";"c)(i), Inv)
    End Function

    Sub NumbersOnly(root As String)
        Dim rowsList As List(Of String()) = Rows(root, "low_ringing_offset")
        Check(rowsList.Count = 18, "low_ringing_offset rows")
        For Each row As String() In rowsList
            Dim got As Double = Fftlog.LowRingingOffset(Arg(row, 0), Arg(row, 1), Arg(row, 2), Arg(row, 3))
            Near(New Double() {got}, Numbers(row(3)), 512 * Eps * Scale(row), "low_ringing_offset")
        Next
    End Sub

    Sub ArrayForm(root As String)
        Dim rowsList As List(Of String()) = Rows(root, "fht")
        Check(rowsList.Count = 18, "fht rows")
        For Each row As String() In rowsList
            Dim a As String() = row(1).Split(";"c)
            Dim got As Double() = Fftlog.Fht(Numbers(a(4)), Arg(row, 0), Arg(row, 2), Arg(row, 3), Arg(row, 1))
            Near(got, Numbers(row(3)), 512 * Eps * Scale(row), "fht")
        Next
    End Sub

    Sub StructureForm(root As String)
        Dim gammaRows As List(Of String()) = Rows(root, "ln_gamma")
        Check(gammaRows.Count = 72, "ln_gamma rows")
        For Each row As String() In gammaRows
            Dim z As Complex = Fftlog.LnGamma(New Complex(Arg(row, 0), Arg(row, 1)))
            Near(Flatten(New Complex() {z}), Numbers(row(3)), 512 * Eps * Scale(row), "ln_gamma")
        Next
        Dim coefRows As List(Of String()) = Rows(root, "coefficients")
        Check(coefRows.Count = 36, "coefficients rows")
        For Each row As String() In coefRows
            Dim c As Complex() = Fftlog.Coefficients(Arg(row, 0), Arg(row, 1), CLng(Arg(row, 2)), Arg(row, 3), Arg(row, 4))
            Near(Flatten(c), Numbers(row(3)), 512 * Eps * Scale(row), "coefficients")
        Next
    End Sub

    Sub SinglePrecision()
        Dim data As Double() = {1, 2, 3, 4, 5, 6, 7, 8}
        Dim floats As Single() = data.Select(Function(v) CSng(v)).ToArray()
        Dim d As Double() = Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0)
        Dim f As Single() = Fftlog.Fht(floats, 0.0F, 0.25F, 0.0F, 0.0F)
        For i As Integer = 0 To d.Length - 1
            Check(Math.Abs(d(i) - f(i)) <= 0.0001 * (1 + Math.Abs(d(i))), "single against double at " & i)
        Next
    End Sub

    Sub Measured()
        Dim data As Double() = {1, 2, 3, 4, 5, 6, 7, 8}
        Dim sd As Double() = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}
        Dim u As RealUncertainty = Fftlog.FhtU(data, sd, 0.0, 0.25, 0.0, 0.0)
        Near(u.Values, Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0), 0.000000000001, "fht_u values")
        Check(u.StdDev.All(Function(s) s > 0), "positive standard deviations")
    End Sub

    Sub Rejected()
        Dim caught As FftlogException = Nothing
        Try
            Fftlog.LogGrid(-1.0, 0.25, 4)
        Catch failure As FftlogException
            caught = failure
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = FftlogErrorKind.Invalid, "kind " & caught.Kind.ToString())
        Check(caught.Argument = "center", "argument " & caught.Argument)
        Check(caught.Reason.Length > 0, "reason")
    End Sub

    Sub PageFunctions(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New HashSet(Of String)(
            GetType(Fftlog).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim section As String = page.Substring(page.IndexOf(vbLf & "## Functions", StringComparison.Ordinal))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(section, "^\| `(\w+)\(", RegexOptions.Multiline)
            Check(names.Contains(m.Groups(1).Value), "no function " & m.Groups(1).Value & " in the assembly")
            count += 1
        Next
        Check(count >= 25, "function lines on the page: " & count)
        Check(Not page.Contains("<!-- package: in preparation -->"), "page still in preparation")
    End Sub
End Module
