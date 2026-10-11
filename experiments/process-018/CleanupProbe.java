import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

// Research fixture only: two synthetic resources, no I/O or cancellation.
// The literal oracle is independent of candidate execution and failure flags.
public final class CleanupProbe {
    static final class Problem extends Exception {
        Problem(String label) { super(label); }
        Problem(String label, boolean suppression) { super(label, null, suppression, false); }
    }
    static final class Fixture {
        final List<String> events = new ArrayList<>();
        final List<String> failures;
        int open, write;
        Fixture(String failures) { this.failures = Arrays.asList(failures.split(",")); }
        void fail(String label) throws Problem {
            if (failures.contains(label)) throw new Problem(label);
        }
        Resource acquire(String name) throws Problem {
            events.add("acquire:" + name);
            fail("acquire:" + name);
            open++;
            return new Resource(this, name);
        }
        void body() throws Problem {
            events.add("body");
            write = 7;
            fail("body");
        }
    }
    static final class Resource implements AutoCloseable {
        final Fixture fixture;
        final String name;
        boolean released;
        Resource(Fixture fixture, String name) { this.fixture = fixture; this.name = name; }
        public void close() throws Problem {
            fixture.events.add("close:" + name);
            if (released) throw new AssertionError("double release");
            fixture.fail("close:" + name);
            released = true;
            fixture.open--;
        }
    }
    static final class Completion {
        String primary = "none";
        final String[] secondary = new String[2];
        int count;
        void add(Problem problem, boolean replacePrimary) {
            if (primary.equals("none")) primary = problem.getMessage();
            else if (replacePrimary) primary = problem.getMessage();
            else {
                if (count == secondary.length) throw new AssertionError("failure bound");
                secondary[count++] = problem.getMessage();
            }
        }
        String render(Fixture f) {
            return String.join(",", f.events) + "|" + primary + "|"
                + String.join(",", Arrays.copyOf(secondary, count)) + "|" + f.open + "|" + f.write;
        }
    }
    static Completion manual(Fixture f, String fault) {
        Completion done = new Completion();
        Resource a = null, b = null;
        try {
            a = f.acquire("A");
            b = f.acquire("B");
            f.body();
        } catch (Problem p) { done.add(p, false); }
        if (b != null) {
            try { b.close(); }
            catch (Problem p) { done.add(p, fault.equals("replace-primary")); }
        }
        if (a != null) {
            try { a.close(); }
            catch (Problem p) { done.add(p, fault.equals("replace-primary")); }
        }
        return done;
    }
    static Completion scoped(Fixture f) {
        Completion done = new Completion();
        try (Resource a = f.acquire("A"); Resource b = f.acquire("B")) {
            f.body();
        } catch (Problem p) {
            done.add(p, false);
            for (Throwable secondary : p.getSuppressed()) {
                if (!(secondary instanceof Problem)) throw new AssertionError("fixture error type");
                done.add((Problem) secondary, false);
            }
        }
        return done;
    }
    static Completion ledger(Fixture f, String fault) {
        Completion done = new Completion();
        Resource[] acquired = new Resource[2];
        int count = 0;
        try {
            acquired[count] = f.acquire("A");
            count++;
            acquired[count] = f.acquire("B");
            count++;
            f.body();
        } catch (Problem p) { done.add(p, false); }
        for (int i = count - 1; i >= 0; i--) {
            if (fault.equals("omit-b") && acquired[i].name.equals("B")) continue;
            try { acquired[i].close(); }
            catch (Problem p) { done.add(p, false); }
        }
        return done;
    }
    static final String[][] CASES = {
        {"normal", "", "acquire:A,acquire:B,body,close:B,close:A|none||0|7"},
        {"acquire-a", "acquire:A", "acquire:A|acquire:A||0|0"},
        {"acquire-b", "acquire:B", "acquire:A,acquire:B,close:A|acquire:B||0|0"},
        {"body", "body", "acquire:A,acquire:B,body,close:B,close:A|body||0|7"},
        {"close-b", "close:B", "acquire:A,acquire:B,body,close:B,close:A|close:B||1|7"},
        {"body-both-close", "body,close:B,close:A",
            "acquire:A,acquire:B,body,close:B,close:A|body|close:B,close:A|2|7"},
        {"acquire-b-close-a", "acquire:B,close:A",
            "acquire:A,acquire:B,close:A|acquire:B|close:A|1|0"},
        {"both-close", "close:B,close:A",
            "acquire:A,acquire:B,body,close:B,close:A|close:B|close:A|2|7"},
        {"body-close-a", "body,close:A",
            "acquire:A,acquire:B,body,close:B,close:A|body|close:A|1|7"}
    };
    static void nativeBoundaries() throws Exception {
        Problem shared = new Problem("shared");
        List<String> trace = new ArrayList<>();
        Throwable observed = null;
        try (AutoCloseable r = () -> { trace.add("close"); throw shared; }) {
            trace.add("body");
            throw shared;
        } catch (Exception ex) { observed = ex; }
        if (!(observed instanceof IllegalArgumentException)
                || !trace.equals(List.of("body", "close")) || shared.getSuppressed().length != 0)
            throw new AssertionError("native self-suppression boundary");
        System.out.println("EDGE\tself-suppression\tIllegalArgumentException\tbody,close\tPASS");

        Problem disabled = new Problem("body", false);
        trace.clear();
        observed = null;
        try (AutoCloseable r = () -> { trace.add("close"); throw new Problem("close"); }) {
            trace.add("body");
            throw disabled;
        } catch (Exception ex) { observed = ex; }
        if (observed != disabled || observed.getSuppressed().length != 0
                || !trace.equals(List.of("body", "close")))
            throw new AssertionError("native disabled-suppression boundary");
        System.out.println("EDGE\tdisabled-suppression\tbody;secondary=0\tbody,close\tPASS");
    }
    public static void main(String[] args) throws Exception {
        String fault = args.length == 0 ? "none" : args[0];
        if (!List.of("none", "omit-b", "replace-primary").contains(fault))
            throw new IllegalArgumentException("unknown fault");
        int failures = 0;
        for (String mode : List.of("manual", "scoped", "ledger")) {
            for (String[] c : CASES) {
                Fixture f = new Fixture(c[1]);
                Completion result = mode.equals("manual") ? manual(f, fault)
                    : mode.equals("scoped") ? scoped(f) : ledger(f, fault);
                String actual = result.render(f);
                boolean ok = c[2].equals(actual);
                System.out.println("ROW\t" + mode + "\t" + c[0] + "\t"
                    + (ok ? "PASS" : "FAIL") + "\t" + actual);
                if (!ok) {
                    failures++;
                    System.out.println("EXPECTED\t" + c[2]);
                }
            }
        }
        nativeBoundaries();
        System.out.println("SUMMARY\trows=27\tfailures=" + failures + "\tfault=" + fault);
        if (failures != 0) System.exit(1);
    }
}
