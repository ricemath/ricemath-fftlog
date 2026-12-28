Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports RiceMath.Fftlog

Module Program
    Function Show(values As Double()) As String
        Dim parts As New List(Of String)
        For Each v As Double In values
            parts.Add(v.ToString("F4", CultureInfo.InvariantCulture))
        Next
        Return String.Join(" ", parts)
    End Function

    Sub Main()
        Dim grid As Double() = Fftlog.LogGrid(1.0, 0.25, 4)
        Dim data As Double() = {1.0, 2.0, 3.0, 4.0}
        Dim transform As Double() = Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0)
        Console.WriteLine("grid: " & Show(grid))
        Console.WriteLine("fht: " & Show(transform))
        Try
            Fftlog.LogGrid(-1.0, 0.25, 4)
        Catch failure As FftlogException
            Console.WriteLine("{0} {1}: {2}", failure.Kind, failure.Argument, failure.Reason)
        End Try
    End Sub
End Module
