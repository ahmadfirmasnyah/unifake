package io.github.ahmadfirmasnyah.unifake;

/** A generation or lifecycle error reported by the native library. */
public final class UniFakeException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    UniFakeException(String message) {
        super(message);
    }
}
