# Methods of src/complex.rs

## Complex::new

What it calculates: the complex number `re + i im`. It stores the two floats, real part first. `const fn`, no check, no unit.

Steps that the code does: put `re` and `im` in the two fields of the struct.

Range and errors: none. It does not check that the parts are finite.

Definition: a complex number is the pair of its real part and its imaginary part.
