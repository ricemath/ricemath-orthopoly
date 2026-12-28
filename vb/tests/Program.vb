Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Orthopoly

' Console test program. Usage: Tests <fixture_results.tsv> <uncertain_reference.tsv> <vb/README.md>
' It returns a non-zero exit code when a test fails.
Module Program
    Private ReadOnly Invariant As CultureInfo = CultureInfo.InvariantCulture

    Function Main(argv As String()) As Integer
        If argv.Length <> 3 Then
            Console.Error.WriteLine("usage: Tests fixture_results.tsv uncertain_reference.tsv README.md")
            Return 2
        End If
        Dim failures As New List(Of String)()
        Check("numbers only", Function() Replay(argv(0), "f64", "legendre_p", AddressOf FormatScalar), failures)
        Check("single", Function() Replay(argv(0), "f32", "legendre_p", AddressOf FormatScalarF32), failures)
        Check("array", Function() Replay(argv(0), "f64", "legendre_p_all", AddressOf FormatArray), failures)
        Check("structure", Function() Replay(argv(0), "f64", "legendre_p_with_derivative", AddressOf FormatDerivative), failures)
        Check("measured number", Function() MeasuredRows(argv(1)), failures)
        Check("rejected input", AddressOf Rejected, failures)
        Check("page names", Function() PageNames(argv(2)), failures)
        For Each f As String In failures
            Console.WriteLine("FAIL " & f)
        Next
        Console.WriteLine(If(failures.Count = 0, "all tests passed", failures.Count.ToString(Invariant) & " tests failed"))
        Return If(failures.Count = 0, 0, 1)
    End Function

    Private Sub Check(name As String, test As Func(Of String), failures As List(Of String))
        Try
            Dim bad As String = test()
            Console.WriteLine(If(bad Is Nothing, "ok   ", "FAIL ") & name)
            If bad IsNot Nothing Then failures.Add(name & ": " & bad)
        Catch e As Exception
            Console.WriteLine("FAIL " & name)
            failures.Add(name & ": " & e.ToString())
        End Try
    End Sub

    ' Hex text of the bits of a number, as in the replay data.
    Private Function HexD(v As Double) As String
        If Double.IsNaN(v) Then Return "nan"
        Return BitConverter.DoubleToUInt64Bits(v).ToString("x16", Invariant)
    End Function

    Private Function HexF(v As Single) As String
        If Single.IsNaN(v) Then Return "nan"
        Return BitConverter.SingleToUInt32Bits(v).ToString("x8", Invariant)
    End Function

    Private Function ParseD(h As String) As Double
        If h = "nan" Then Return Double.NaN
        Return BitConverter.UInt64BitsToDouble(ULong.Parse(h, NumberStyles.HexNumber, Invariant))
    End Function

    Private Function ParseF(h As String) As Single
        If h = "nan" Then Return Single.NaN
        Return BitConverter.UInt32BitsToSingle(UInteger.Parse(h, NumberStyles.HexNumber, Invariant))
    End Function

    ' A row of the replay data has: CALL, kind, name, arguments, status, result.
    ' Arguments are tokens with a letter: i integer, x number (hex bits).
    Private Function Order(token As String) As UIntPtr
        Return New UIntPtr(ULong.Parse(token.Substring(1), Invariant))
    End Function

    Private Function FormatScalar(args As String()) As String
        Return "x" & HexD(Orthopoly.LegendreP(Order(args(0)), ParseD(args(1).Substring(1))))
    End Function

    Private Function FormatScalarF32(args As String()) As String
        Return "x" & HexF(Orthopoly.LegendreP(Order(args(0)), ParseF(args(1).Substring(1))))
    End Function

    Private Function FormatArray(args As String()) As String
        Dim all As Double() = Orthopoly.LegendrePAll(ParseD(args(0).Substring(1)), Integer.Parse(args(1).Substring(1), Invariant))
        Return "a" & String.Join(",", all.Select(Function(v) HexD(v)))
    End Function

    Private Function FormatDerivative(args As String()) As String
        Dim d As Derivative = Orthopoly.LegendrePWithDerivative(Order(args(0)), ParseD(args(1).Substring(1)))
        Return "x" & HexD(d.Value) & " x" & HexD(d.Slope)
    End Function

    ' Given the results of the C library, the Visual Basic call gives the same bits, or an error.
    Private Function Replay(path As String, kind As String, name As String, format As Func(Of String(), String)) As String
        Dim done As Integer = 0
        Dim bad As Integer = 0
        For Each line As String In File.ReadLines(path)
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "CALL" OrElse f(1) <> kind OrElse f(2) <> name Then Continue For
            Dim args As String() = f(3).Split(" "c)
            Dim got As String
            Dim failed As Boolean = False
            Try
                got = format(args)
            Catch e As OrthopolyException
                failed = True
                got = "error " & e.Kind.ToString()
            End Try
            If f(4) = "0" Then
                If failed OrElse got <> f(5) Then
                    bad += 1
                    If bad <= 5 Then Console.WriteLine("MISMATCH " & line & " -> " & got)
                End If
            ElseIf Not failed Then
                bad += 1
                If bad <= 5 Then Console.WriteLine("NO ERROR " & line)
            End If
            done += 1
        Next
        Console.WriteLine(name & " " & kind & ": " & done.ToString(Invariant) & " calls, " & bad.ToString(Invariant) & " differ")
        If done = 0 Then Return "no rows for " & name
        Return If(bad = 0, Nothing, bad.ToString(Invariant) & " of " & done.ToString(Invariant) & " calls differ")
    End Function

    Private Function Close(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 0.000000001 * Math.Max(Math.Abs(b), 1.0)
    End Function

    ' Given the reference table, the partial derivatives and the standard deviation agree at 1e-9.
    Private Function MeasuredRows(path As String) As String
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(path)
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "legendre_p" Then Continue For
            Dim n As UIntPtr = New UIntPtr(ULong.Parse(f(2), Invariant))
            Dim x As Double = Double.Parse(f(3), Invariant)
            Dim want As Double = Double.Parse(f(4), Invariant)
            Dim r As MeasuredDerivative = Orthopoly.LegendrePWithDerivative(n, New Measured(x, 0.1))
            Dim o As MeasuredResult = If(f(1) = "value", r.Value, r.Slope)
            If Not o.IsAvailable Then Continue For
            If o.Gradient.Count <> 1 OrElse Not Close(o.Gradient(0), want) Then Return line & ": partial " & o.Gradient(0).ToString("R", Invariant)
            If o.Warnings.Count = 0 AndAlso Not Close(o.StdDev, Math.Abs(want) * 0.1) Then Return line & ": std_dev " & o.StdDev.ToString("R", Invariant)
            rows += 1
        Next
        Console.WriteLine("measured reference: " & rows.ToString(Invariant) & " rows")
        Return If(rows > 20, Nothing, "too few rows: " & rows.ToString(Invariant))
    End Function

    ' Given a rejected input, the exception has the kind and the field.
    Private Function Rejected() As String
        Try
            Orthopoly.LegendreP(New UIntPtr(Orthopoly.MaxOrder().ToUInt64() + 1UL), 0.5)
            Return "no exception for a large order"
        Catch e As OrthopolyException
            If e.Kind <> ErrorKind.OrderTooLarge OrElse e.Name <> "n" OrElse e.Limit <> Orthopoly.MaxOrder().ToUInt64() Then
                Return "wrong detail: " & e.Kind.ToString() & " " & e.Name
            End If
        End Try
        Try
            Orthopoly.LegendreP(New UIntPtr(3UL), Double.NaN)
            Return "no exception for NaN"
        Catch e As OrthopolyException
            If e.Kind <> ErrorKind.InvalidInput Then Return "wrong kind for NaN: " & e.Kind.ToString()
        End Try
        Return Nothing
    End Function

    ' Given the page, each function name of its sections and table is a method of the assembly.
    Private Function PageNames(path As String) As String
        Dim methods As New HashSet(Of String)(
            GetType(Orthopoly).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim names As New List(Of String)()
        For Each m As Match In Regex.Matches(File.ReadAllText(path), "^### (\w+)$|^\| `(\w+)` \|", RegexOptions.Multiline)
            names.Add(If(m.Groups(1).Success, m.Groups(1).Value, m.Groups(2).Value))
        Next
        Dim missing As New List(Of String)()
        For Each name As String In names
            Dim stem As String = If(name.EndsWith("U", StringComparison.Ordinal), name.Substring(0, name.Length - 1), name)
            If Not methods.Contains(name) AndAlso Not methods.Contains(stem) Then missing.Add(name)
        Next
        Console.WriteLine("page names: " & names.Count.ToString(Invariant) & " names, " & missing.Count.ToString(Invariant) & " missing")
        If names.Count < 80 Then Return "too few names on the page"
        Return If(missing.Count = 0, Nothing, "not in the assembly: " & String.Join(", ", missing))
    End Function
End Module
