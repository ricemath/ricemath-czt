# Blood compiler fault records

This file gives Blood developers small cases that reproduce tool faults.
Each fault has its own section and a verified workaround when one exists.

A fault section has these parts:

- A title and the smallest complete reproducer in a code block.
- The complete package.blood declaration.
- Exact commands, including blood --version output.
- OS version and processor architecture.
- Expected output.
- Actual output with full messages.
- Workaround.
- Investigation notes.

No compiler fault has been confirmed for this package. The following language limit prevents one API shape.

## Mutable tuple of slice views (Blood 0.0.25 language limit)

The Rust `zoom_fft_u` output argument is a tuple of two mutable slices.
Blood accepts this parameter type. It cannot make a writable caller argument
from two slice views. Both precision forms are omitted. Changing the argument
list would change the API. Copying the views would lose the output writes.

Smallest complete source (`main.blood`):

```blood
namespace tuple_limit
pub fn fill(mut output: ([f64], [f64])) {
    let (values, variances) = output
    values[0] = 1.0
    variances[0] = 2.0
}
test "mutable tuple of slices" {
    let values = [0.0f64]
    let variances = [0.0f64]
    let output = (values[0..1], variances[0..1])
    fill(mut output)
    assert values[0] == 1.0
}
```

Complete `package.blood`:

```blood
Package { name: "tuple_limit", version: "0.1.0", caps: [] }
```

Exact commands, from the directory that holds these two files:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check
```

Version: `blood 0.0.25 (store vintage #e480e909)`.
OS version: Linux 7.0.0-1022-gcp. Architecture: x86_64.

Expected enhancement: construct two exclusive slice views in one tuple. The
call writes `1.0` into the first array and `2.0` into the second array.
Actual output (exit 1):

```text
[access] rejected cannot_mutate_immutable_borrow: cannot mutate local `output` through an immutable borrow — bind a mutable owner or `.clone()` it (tuple_limit:tuple_limit.mutable tuple of slices) at main.blood:11:5 (expr 17)
  --> main.blood:11:5
   |
11 |     fill(mut output)
  hint: mutate a writable copy if cloneable (`let owned = output.clone()`, or `.to_vec()` for a slice); to write a `for` loop element in place, iterate `for output in mut xs`
error: 1 definition(s) refused
```

Workaround: omit `zoom_fft_u` and `zoom_fft_u_f32`. The other uncertainty
functions use separate output parameters and remain available.
Investigation: a tuple of fixed arrays is refused as a type mismatch. Slice
views have the right type but are read-only. Destructuring the tuple in the
callee removes an earlier ownership lowering refusal. It does not make the
caller views writable. The reproducer has 13 source lines and one package line.
No compiler or language change was made.
