package com.ricemath.fftlog;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.TimeUnit;

/** Compile the user page example and compare its documented output. */
public final class PageExample {
    private PageExample() { }
    private static String block(String text, String tag) {
        String start="```"+tag+"\n";
        int position=text.indexOf(start);
        if(position<0) throw new AssertionError("missing block "+tag);
        int end=text.indexOf("```",position+start.length());
        return text.substring(position+start.length(),end);
    }
    private static void execute(ProcessBuilder builder) throws Exception {
        var process=builder.start();
        if(!process.waitFor(10,TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("page example timeout");
        }
        if(process.exitValue()!=0) throw new AssertionError("page example failed "+builder.command());
    }
    /** Run the exact example from the user page.
     * @param args native library path
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        String page=Files.readString(Path.of("java/README.md"));
        Path directory=Files.createTempDirectory(Path.of("target"),"java-page-").toAbsolutePath();
        Path source=directory.resolve("Example.java");
        Files.writeString(source,block(page,"java"));
        String bin=Path.of(System.getProperty("java.home"),"bin").toString();
        execute(new ProcessBuilder(Path.of(bin,"javac").toString(),"--release","22","-Xlint:all","-Werror",
                "-cp","target/java","-d",directory.toString(),source.toString()).inheritIO());
        Path output=directory.resolve("output.txt");
        execute(new ProcessBuilder(Path.of(bin,"java").toString(),"-XX:-UsePerfData",
                "--enable-native-access=ALL-UNNAMED","-Dricemath.fftlog.lib="+args[0],
                "-cp",directory+java.io.File.pathSeparator+"target/java","Example")
                .redirectOutput(output.toFile()).redirectError(ProcessBuilder.Redirect.INHERIT));
        if(!Files.readString(output).replace("\r\n","\n").equals(block(page,"text"))) {
            throw new AssertionError("documented output differs from example output");
        }
        System.out.println("JAVA USER PAGE EXAMPLE GREEN");
    }
}
