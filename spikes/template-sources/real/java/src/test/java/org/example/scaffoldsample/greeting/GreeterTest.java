package org.example.scaffoldsample.greeting;

/** Plain test runner: the spike has no build tool. */
public final class GreeterTest {
    private GreeterTest() {}

    public static void main(String[] args) {
        String got = new Greeter().greet("Ada");
        String want = "Hello Ada, from scaffold-sample";
        if (!got.equals(want)) {
            throw new AssertionError("greet() = " + got + ", want " + want);
        }
        System.out.println("GreeterTest passed");
    }
}
