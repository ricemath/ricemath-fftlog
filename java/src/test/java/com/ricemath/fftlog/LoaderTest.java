package com.ricemath.fftlog;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.concurrent.TimeUnit;

/** Loader precedence, bundled resource, system path and failure diagnostics. */
public final class LoaderTest {
    private LoaderTest() { }
    private static String platform;
    private static void run(String classPath, String environment, String property,
            String systemPath, String outcome) throws Exception {
        var arguments=new ArrayList<>(List.of(Path.of(System.getProperty("java.home"),"bin","java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED", "-Djava.library.path="+systemPath));
        if(property!=null) arguments.add("-Dricemath.fftlog.lib="+property);
        if(platform!=null) arguments.add("-Dricemath.fftlog.platform="+platform);
        arguments.addAll(List.of("-cp",classPath,"com.ricemath.fftlog.LoaderProbe",outcome));
        var builder=new ProcessBuilder(arguments).inheritIO();
        builder.environment().remove("RICEMATH_FFTLOG_LIB");
        if(environment!=null) builder.environment().put("RICEMATH_FFTLOG_LIB",environment);
        var process=builder.start();
        if(!process.waitFor(5,TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader child timeout");
        }
        if(process.exitValue()!=0) throw new AssertionError("loader child failed: "+arguments);
    }
    /** Run loader checks in fresh JVMs.
     * @param args native library path
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        Path library=Path.of(args[0]).toAbsolutePath();
        Path temporary=Files.createTempDirectory(Path.of("target"),"java-loader-").toAbsolutePath();
        String missing=temporary.resolve("missing-library").toString();
        String classes=Path.of("target/java").toAbsolutePath().toString();
        run(classes,missing,library.toString(),temporary.toString(),"success");
        run(classes,library.toString(),missing,temporary.toString(),"failure");
        run(classes,library.toString(),null,temporary.toString(),"success");
        run(classes,null,null,library.getParent().toString(),"success");
        run(classes,null,null,temporary.toString(),"failure");
        Path jar=temporary.resolve("binding.jar");
        try(var output=new JarOutputStream(Files.newOutputStream(jar));
                var paths=Files.walk(Path.of(classes))) {
            for(Path file:paths.filter(Files::isRegularFile).toList()) {
                String name=Path.of(classes).relativize(file).toString().replace('\\','/');
                output.putNextEntry(new JarEntry(name));
                Files.copy(file,output);
                output.closeEntry();
            }
            output.putNextEntry(new JarEntry("com/ricemath/fftlog/_lib/"+library.getFileName()));
            Files.copy(library,output);
            output.closeEntry();
        }
        run(jar.toString(),null,null,temporary.toString(),"success");
        run(jar.toString(),missing,null,temporary.toString(),"failure");
        Path packed=temporary.resolve("packed.jar");
        String os=System.getProperty("os.name").toLowerCase();
        String arch=System.getProperty("os.arch").toLowerCase();
        String here=(os.contains("win")?"windows":os.contains("mac")?"macos":"linux")+"-"
                +(arch.equals("aarch64")||arch.equals("arm64")?"aarch64":"x86_64");
        try(var output=new JarOutputStream(Files.newOutputStream(packed));
                var paths=Files.walk(Path.of(classes))) {
            for(Path file:paths.filter(Files::isRegularFile).toList()) {
                output.putNextEntry(new JarEntry(Path.of(classes).relativize(file).toString().replace('\\','/')));
                Files.copy(file,output);
                output.closeEntry();
            }
            output.putNextEntry(new JarEntry("native/"+here+"/"+library.getFileName()));
            Files.copy(library,output);
            output.closeEntry();
        }
        run(packed.toString(),null,null,temporary.toString(),"success");
        platform="plan9-riscv";
        run(packed.toString(),null,null,temporary.toString(),"failure");
        platform=null;
        System.out.println("JAVA LOADER GREEN: property, environment, jar, system path, errors");
    }
}
