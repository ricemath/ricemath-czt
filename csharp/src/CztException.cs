using System;

namespace RiceMath.Czt;

/// <summary>The kind of an error that the C library reports.</summary>
public enum CztErrorKind
{
    /// <summary>An input breaks a rule.</summary>
    InvalidInput = 1,

    /// <summary>A length is wrong.</summary>
    Length = 2,

    /// <summary>A result does not fit.</summary>
    Overflow = 3,

    /// <summary>A pointer is null.</summary>
    NullPointer = 4,

    /// <summary>Any other failure.</summary>
    Internal = 5,
}

/// <summary>The error of a call that the C library rejects.</summary>
public sealed class CztException : Exception
{
    /// <summary>Create the error.</summary>
    /// <param name="kind">The kind of the error.</param>
    /// <param name="argument">The name of the argument that caused it.</param>
    /// <param name="reason">The reason in plain words.</param>
    public CztException(CztErrorKind kind, string argument, string reason)
        : base($"{kind}: argument '{argument}': {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>Gets the kind of the error.</summary>
    public CztErrorKind Kind { get; }

    /// <summary>Gets the name of the argument that caused the error.</summary>
    public string Argument { get; }

    /// <summary>Gets the reason in plain words.</summary>
    public string Reason { get; }

    internal static CztErrorKind KindOf(int status) => status switch
    {
        1 => CztErrorKind.InvalidInput,
        2 => CztErrorKind.Length,
        3 => CztErrorKind.Overflow,
        4 => CztErrorKind.NullPointer,
        _ => CztErrorKind.Internal,
    };
}
