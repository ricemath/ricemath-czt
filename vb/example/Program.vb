Imports System
Imports RiceMath.Czt

Module Example
    Sub Main()
        Dim x(5) As Complex64
        For i As Integer = 0 To 5
            x(i) = New Complex64(1.0, 0.0)
        Next
        Dim result As Complex64() = Spectrum.CztSpiral(x, New Complex64(1.0, 0.0), New Complex64(0.5, 0.0), 3)
        For Each c As Complex64 In result
            Console.WriteLine("{0} {1}", c.Re, c.Im)
        Next
    End Sub
End Module
