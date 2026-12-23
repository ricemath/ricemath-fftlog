package com.ricemath.fftlog;

import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;
import java.lang.annotation.ElementType;

/** Names the C symbol used by a wrapper. */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
@interface NativeFunction {
    String value();
}
