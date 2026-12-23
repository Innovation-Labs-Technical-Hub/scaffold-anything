package {{ java_package }}.greeting;

/** Domain service of the {{ slug }} project. */
public final class Greeter {
    private final String project = "{{ slug }}";

    /** Returns the greeting of {{ pascal }} for a name. */
    public String greet(String name) {
        return "Hello " + name + ", from " + project;
    }
}
