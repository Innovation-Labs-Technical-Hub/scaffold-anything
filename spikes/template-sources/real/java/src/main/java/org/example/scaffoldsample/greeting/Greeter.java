package org.example.scaffoldsample.greeting;

/** Domain service of the scaffold-sample project. */
public final class Greeter {
    private final String project = "scaffold-sample";

    /** Returns the greeting of ScaffoldSample for a name. */
    public String greet(String name) {
        return "Hello " + name + ", from " + project;
    }
}
