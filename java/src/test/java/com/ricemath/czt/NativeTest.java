package com.ricemath.czt;

/** Tests of the loader: the platform names and the error for a platform that the jar does not hold. */
public final class NativeTest {
    private NativeTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Run the tests.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        check(Native.osKey("Linux").equals("linux"), "linux");
        check(Native.osKey("Mac OS X").equals("macos"), "macos");
        check(Native.osKey("Windows 11").equals("windows"), "windows");
        check(Native.archKey("amd64").equals("x86_64"), "amd64");
        check(Native.archKey("arm64").equals("aarch64"), "arm64");
        check(Native.fileName("windows").equals("ricemath_czt_capi.dll"), "dll");
        // Given a platform that the jar does not hold, when the loader runs, then the error names it and the property.
        try {
            Native.load(null, "Windows 11", "riscv64");
            throw new AssertionError("no error for a missing platform");
        } catch (IllegalStateException error) {
            String text = error.getMessage();
            check(text.contains("windows-riscv64"), "platform in message: " + text);
            check(text.contains("ricemath.czt.lib"), "property in message: " + text);
        }
        System.out.println("NativeTest ok");
    }
}
