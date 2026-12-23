package {{ java_package }};

import {{ java_package }}.greeting.Greeter;

/** Entry point of {{ pascal }}. */
public final class App {
    private App() {}

    public static void main(String[] args) {
        System.out.println(new Greeter().greet("world"));
    }
}
