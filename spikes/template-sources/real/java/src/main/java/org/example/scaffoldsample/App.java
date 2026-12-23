package org.example.scaffoldsample;

import org.example.scaffoldsample.greeting.Greeter;

/** Entry point of ScaffoldSample. */
public final class App {
    private App() {}

    public static void main(String[] args) {
        System.out.println(new Greeter().greet("world"));
    }
}
