Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Czt

' Tests of the Visual Basic calls over the C# assembly: one function of each form,
' the replay of the data that the C# tests replay, and the names of the page.
Module Program
    Private root As String = String.Empty

    Function Main(args As String()) As Integer
        root = If(args.Length > 0, args(0), FindRoot())
        Dim tests As New List(Of KeyValuePair(Of String, Action))()
        tests.Add(New KeyValuePair(Of String, Action)("numbers only", AddressOf NumbersOnly))
        tests.Add(New KeyValuePair(Of String, Action)("single", AddressOf SinglePrecision))
        tests.Add(New KeyValuePair(Of String, Action)("array", AddressOf ArrayForm))
        tests.Add(New KeyValuePair(Of String, Action)("structure", AddressOf StructureForm))
        tests.Add(New KeyValuePair(Of String, Action)("standard deviation", AddressOf StandardDeviation))
        tests.Add(New KeyValuePair(Of String, Action)("rejected input", AddressOf RejectedInput))
        tests.Add(New KeyValuePair(Of String, Action)("replay", AddressOf Replay))
        tests.Add(New KeyValuePair(Of String, Action)("independent extensions", AddressOf FreshExtensions))
        tests.Add(New KeyValuePair(Of String, Action)("page names", AddressOf PageNames))
        Dim failed As Integer = 0
        For Each t As KeyValuePair(Of String, Action) In tests
            Try
                t.Value.Invoke()
                Console.WriteLine("ok   " & t.Key)
            Catch ex As Exception
                failed += 1
                Console.WriteLine("FAIL " & t.Key & ": " & ex.Message)
            End Try
        Next
        Console.WriteLine(If(failed = 0, "ALL TESTS PASSED", failed.ToString(CultureInfo.InvariantCulture) & " TESTS FAILED"))
        Return If(failed = 0, 0, 1)
    End Function

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "tests", "fixtures", "values.tsv"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("the repository root was not found")
        Return dir
    End Function

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Numbers(text As String) As Double()
        If text.Length = 0 Then Return New Double() {}
        Return text.Split(","c).Select(Function(t) Double.Parse(t, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Pairs(flat As Double()) As Complex64()
        Return Enumerable.Range(0, flat.Length \ 2).Select(Function(i) New Complex64(flat(2 * i), flat(2 * i + 1))).ToArray()
    End Function

    Private Function Pairs32(flat As Double()) As Complex32()
        Return Enumerable.Range(0, flat.Length \ 2).Select(Function(i) New Complex32(CSng(flat(2 * i)), CSng(flat(2 * i + 1)))).ToArray()
    End Function

    Private Function Flat(values As Complex64()) As Double()
        Return values.SelectMany(Function(c) New Double() {c.Re, c.Im}).ToArray()
    End Function

    Private Function Flat(values As Complex32()) As Double()
        Return values.SelectMany(Function(c) New Double() {c.Re, c.Im}).ToArray()
    End Function

    Private Function Narrow(values As Double()) As Single()
        Return values.Select(Function(v) CSng(v)).ToArray()
    End Function

    Private Function Widen(values As Single()) As Double()
        Return values.Select(Function(v) CDbl(v)).ToArray()
    End Function

    ' Given low 0, high 1 and m 4, then the frequencies are 0, 0.25, 0.5 and 0.75.
    Private Sub NumbersOnly()
        Dim f As Double() = Spectrum.BandFrequencies(0.0, 1.0, False, 4)
        Check(f.Length = 4, "length")
        Dim expected As Double() = {0.0, 0.25, 0.5, 0.75}
        For i As Integer = 0 To 3
            Check(Math.Abs(f(i) - expected(i)) < 0.000000000001, "frequency " & i.ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Given Single input, then the Single form of the function gives Single results.
    Private Sub SinglePrecision()
        Dim x As Complex32() = {New Complex32(1.0F, 0.0F), New Complex32(1.0F, 0.0F), New Complex32(1.0F, 0.0F), New Complex32(1.0F, 0.0F)}
        Dim r As Complex32() = Spectrum.Czt(x, 0.0F, 0.25F, 2)
        Check(r.Length = 2, "length")
        Check(Math.Abs(r(0).Re - 4.0F) < 0.0001F AndAlso Math.Abs(r(0).Im) < 0.0001F, "first value")
        Check(Math.Abs(r(1).Re) < 0.0001F AndAlso Math.Abs(r(1).Im) < 0.0001F, "second value")
    End Sub

    ' Given an array of complex samples, then the direct sum and the fast transform agree.
    Private Sub ArrayForm()
        Dim x As Complex64() = Enumerable.Range(0, 16).Select(Function(i) New Complex64(i Mod 3, -i)).ToArray()
        Dim direct As Complex64() = Spectrum.CztDirect(x, 0.01, 0.03, 12)
        Dim fast As Complex64() = Spectrum.Czt(x, 0.01, 0.03, 12)
        Check(direct.Length = 12 AndAlso fast.Length = 12, "lengths")
        For i As Integer = 0 To 11
            Check(Math.Abs(direct(i).Re - fast(i).Re) < 0.000000001 AndAlso Math.Abs(direct(i).Im - fast(i).Im) < 0.000000001, "direct and fast differ")
        Next
    End Sub

    ' Given a structure argument, then the spiral of three ones gives 3, 1.75 and 1.3125.
    Private Sub StructureForm()
        Dim x As Complex64() = Enumerable.Repeat(New Complex64(1.0, 0.0), 3).ToArray()
        Dim r As Complex64() = Spectrum.CztSpiral(x, New Complex64(1.0, 0.0), New Complex64(0.5, 0.0), 3)
        Dim expected As Double() = {3.0, 1.75, 1.3125}
        Check(r.Length = 3, "length")
        For i As Integer = 0 To 2
            Check(Math.Abs(r(i).Re - expected(i)) < 0.000000001 AndAlso Math.Abs(r(i).Im) < 0.000000001, "spiral value " & i.ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Given a standard deviation, then the result has values and variances, and the amplitude has its standard deviation.
    Private Sub StandardDeviation()
        Dim x As Complex64() = {New Complex64(1.0, 0.0)}
        Dim sd As Complex64() = {New Complex64(1.0, 1.0)}
        Dim u As Uncertain64 = Spectrum.CztU(x, sd, 0.0, 0.25, 4)
        Check(u.Values.Length = 4 AndAlso u.Variances.Length = 4, "lengths")
        Check(Math.Abs(u.Values(0).Re - 1.0) < 0.000000000001, "value")
        Check(Math.Abs(u.Variances(0).Re - 1.0) < 0.000000000001 OrElse Math.Abs(u.Variances(0).Re - 0.5) < 0.000000000001, "variance of the real part")
        Dim p As AmplitudePhase64 = Spectrum.AmplitudePhaseU(New Complex64(10.0, 0.0), New Variance64(0.01, 0.04, 0.0))
        Check(Math.Abs(p.Amplitude - 0.1) < 0.000000000001 AndAlso Math.Abs(p.Phase - 0.02) < 0.000000000001, "uncertainty of 10")
    End Sub

    ' Given a step of 2, then the call throws CztException with the kind InvalidInput and the field step.
    Private Sub RejectedInput()
        Dim two As Complex64() = {New Complex64(1.0, 0.0), New Complex64(0.0, 0.0)}
        Try
            Spectrum.Czt(two, 0.0, 2.0, 1)
        Catch ex As CztException
            Check(ex.Kind = CztErrorKind.InvalidInput, "kind: " & ex.Kind.ToString())
            Check(ex.Argument = "step", "argument: " & ex.Argument)
            Check(ex.Reason = "must be from -1 to 1 cycles for each sample", "reason: " & ex.Reason)
            Check(ex.Message.Contains("step", StringComparison.Ordinal), "message")
            Return
        End Try
        Throw New InvalidOperationException("no error for step")
    End Sub

    ' Given the rows of tests/fixtures/values.tsv, then the values match the oracle at the tolerance of the C# test.
    Private Sub Replay()
        Dim lines As String() = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"))
        Dim rows As Integer = 0
        For Each isSingle As Boolean In New Boolean() {False, True}
            Dim epsilon As Double = Math.Pow(2, If(isSingle, -23, -52))
            For Each line As String In lines.Skip(2).Where(Function(l) l.Length > 0)
                Dim row As String() = line.Split(ControlChars.Tab)
                Check(row(2).Length = 0, "error rows are not replayed")
                Dim a As String() = row(1).Split(";"c)
                Dim v As Double() = a.Where(Function(t) t.Length > 0 AndAlso Not t.Contains(",")).Select(Function(t) Double.Parse(t, CultureInfo.InvariantCulture)).ToArray()
                Dim scale As Double = If(row(4).Length = 0, 0.0, Double.Parse(row(4), CultureInfo.InvariantCulture))
                Dim expected As Double() = Numbers(row(3))
                Dim got As Double()
                Dim bound As Double
                Select Case row(0)
                    Case "czt"
                        Dim x As Double() = Numbers(a(3))
                        Dim m As Integer = CInt(v(2))
                        If isSingle Then
                            got = Flat(Spectrum.Czt(Pairs32(x), CSng(v(0)), CSng(v(1)), m))
                        Else
                            got = Flat(Spectrum.Czt(Pairs(x), v(0), v(1), m))
                        End If
                        bound = scale * 32 * (x.Length \ 2 + 1)
                    Case "czt_spiral"
                        Dim x As Double() = Numbers(a(5))
                        Dim m As Integer = CInt(v(4))
                        If isSingle Then
                            got = Flat(Spectrum.CztSpiral(Pairs32(x), New Complex32(CSng(v(0)), CSng(v(1))), New Complex32(CSng(v(2)), CSng(v(3))), m))
                        Else
                            got = Flat(Spectrum.CztSpiral(Pairs(x), New Complex64(v(0), v(1)), New Complex64(v(2), v(3)), m))
                        End If
                        bound = scale * 16 * (x.Length \ 2) * (m + 1)
                    Case "zoom_fft"
                        Dim flat2 As Double() = Numbers(a(5))
                        Dim x As Double() = Enumerable.Range(0, flat2.Length \ 2).Select(Function(i) flat2(2 * i)).ToArray()
                        Dim m As Integer = CInt(v(3))
                        Dim include As Boolean = (v(4) = 1)
                        If isSingle Then
                            got = Flat(Spectrum.ZoomFft(Narrow(x), CSng(v(0)), CSng(v(1)), CSng(v(2)), include, m))
                        Else
                            got = Flat(Spectrum.ZoomFft(x, v(0), v(1), v(2), include, m))
                        End If
                        bound = scale * 32 * (x.Length + 1)
                    Case "band_frequencies"
                        Dim m As Integer = CInt(v(2))
                        Dim include As Boolean = (Integer.Parse(a(3), CultureInfo.InvariantCulture) = 1)
                        If isSingle Then
                            got = Widen(Spectrum.BandFrequencies(CSng(v(0)), CSng(v(1)), include, m))
                        Else
                            got = Spectrum.BandFrequencies(v(0), v(1), include, m)
                        End If
                        bound = v(1) * 4
                    Case Else
                        Throw New InvalidOperationException("unknown function " & row(0))
                End Select
                Check(got.Length = expected.Length, "length of row " & row(0))
                For i As Integer = 0 To got.Length - 1
                    Check(Math.Abs(got(i) - expected(i)) <= bound * epsilon, row(0) & " differs at " & i.ToString(CultureInfo.InvariantCulture))
                Next
                rows += 1
            Next
        Next
        Check(rows > 180, "too few rows replayed: " & rows.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given the table of vb/README.md, then each function name of it is a method of Spectrum.
    ' Given independent mpmath rows, when both precisions run, then all numeric fields agree.
    Private Sub FreshExtensions()
        For Each small As Boolean In New Boolean() {False, True}
            Dim counts As New Dictionary(Of String, Integer)()
            Dim epsilon As Double = Math.Pow(2, If(small, -23, -52))
            For Each line As String In File.ReadAllLines(Path.Combine(root, "tests/sverif/generated/fresh_points.tsv")).Skip(2)
                Dim row As String() = line.Split(ControlChars.Tab)
                Dim name As String = row(0)
                If Not name.EndsWith("_u", StringComparison.Ordinal) Then Continue For
                Dim a As String() = row(1).Split(";"c)
                Dim want As Double() = Numbers(row(2))
                Dim got As Double()
                Dim bound As Double
                If name = "amplitude_phase_u" Then
                    Dim p As Double() = a.Select(Function(t) Double.Parse(t, CultureInfo.InvariantCulture)).ToArray()
                    If small Then
                        Dim r As AmplitudePhase32 = Spectrum.AmplitudePhaseU(New Complex32(CSng(p(0)), CSng(p(1))), New Variance32(CSng(p(2)), CSng(p(3)), CSng(p(4))))
                        got = New Double() {r.Amplitude, r.Phase}
                    Else
                        Dim r As AmplitudePhase64 = Spectrum.AmplitudePhaseU(New Complex64(p(0), p(1)), New Variance64(p(2), p(3), p(4)))
                        got = New Double() {r.Amplitude, r.Phase}
                    End If
                    bound = 64 * epsilon
                Else
                    Dim start As Double = Double.Parse(a(0), CultureInfo.InvariantCulture)
                    Dim stepSize As Double = Double.Parse(a(1), CultureInfo.InvariantCulture)
                    Dim m As Integer = Integer.Parse(a(2), CultureInfo.InvariantCulture)
                    Dim x As Double() = Numbers(a(3))
                    Dim sd As Double() = Numbers(a(4))
                    Dim realX As Double() = Enumerable.Range(0, x.Length \ 2).Select(Function(i) x(2 * i)).ToArray()
                    Dim realSd As Double() = Enumerable.Range(0, sd.Length \ 2).Select(Function(i) sd(2 * i)).ToArray()
                    If small Then
                        Dim u As Uncertain32
                        Select Case name
                            Case "czt_u"
                                u = Spectrum.CztU(Pairs32(x), Pairs32(sd), CSng(start), CSng(stepSize), m)
                            Case "frft_u"
                                u = Spectrum.FrftU(Pairs32(x), Pairs32(sd), CSng(stepSize))
                            Case "dtft_band_u"
                                u = Spectrum.DtftBandU(Pairs32(x), Pairs32(sd), CSng(start), CSng(stepSize), m)
                            Case "dtft_band_real_u"
                                u = Spectrum.DtftBandRealU(Narrow(realX), Narrow(realSd), CSng(start), CSng(stepSize), m)
                            Case "zoom_fft_u"
                                u = Spectrum.ZoomFftU(Narrow(realX), Narrow(realSd), CSng(start), CSng(start + m * stepSize), 1.0F, False, m)
                            Case Else
                                Throw New InvalidOperationException(name)
                        End Select
                        got = Flat(u.Values).Concat(u.Variances.SelectMany(Function(v) New Double() {v.Re, v.Im, v.Cov})).ToArray()
                    Else
                        Dim u As Uncertain64
                        Select Case name
                            Case "czt_u"
                                u = Spectrum.CztU(Pairs(x), Pairs(sd), start, stepSize, m)
                            Case "frft_u"
                                u = Spectrum.FrftU(Pairs(x), Pairs(sd), stepSize)
                            Case "dtft_band_u"
                                u = Spectrum.DtftBandU(Pairs(x), Pairs(sd), start, stepSize, m)
                            Case "dtft_band_real_u"
                                u = Spectrum.DtftBandRealU(realX, realSd, start, stepSize, m)
                            Case "zoom_fft_u"
                                u = Spectrum.ZoomFftU(realX, realSd, start, start + m * stepSize, 1.0, False, m)
                            Case Else
                                Throw New InvalidOperationException(name)
                        End Select
                        got = Flat(u.Values).Concat(u.Variances.SelectMany(Function(v) New Double() {v.Re, v.Im, v.Cov})).ToArray()
                    End If
                    bound = Math.Max(1, Double.Parse(row(4), CultureInfo.InvariantCulture)) * 32 * (x.Length \ 2 + 1) * (m + 1) * epsilon
                End If
                Check(got.Length = want.Length, "size of " & name)
                For i As Integer = 0 To want.Length - 1
                    Check(Math.Abs(got(i) - want(i)) <= bound, "mpmath " & name & " field " & i.ToString(CultureInfo.InvariantCulture))
                Next
                If Not counts.ContainsKey(name) Then counts(name) = 0
                counts(name) += 1
            Next
            Check(counts.Count = 6 AndAlso counts.Values.All(Function(n) n = 20), "all extension rows")
        Next
    End Sub

    Private Sub PageNames()
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As List(Of String) = Regex.Matches(page, "^\| `(\w+)\(", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Check(names.Count >= 17, "too few names on the page: " & names.Count.ToString(CultureInfo.InvariantCulture))
        Dim methods As MethodInfo() = GetType(Spectrum).GetMethods(BindingFlags.Public Or BindingFlags.Static)
        For Each name As String In names
            Check(methods.Any(Function(m) m.Name = name), "no method " & name)
        Next
    End Sub
End Module
